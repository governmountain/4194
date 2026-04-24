use qengine_core::config::OptimizerConfig;
use datafusion::common::tree_node::{Transformed, TreeNode};
use datafusion::error::Result;
use datafusion::optimizer::{OptimizerConfig, OptimizerRule};
use datafusion::logical_expr::{
    LogicalPlan,
    Filter,
    Projection,
    Join,
    Aggregate,
    Sort,
    Limit,
    TableScan,
    Expr,
    Operator,
    lit,
    col,
};
use datafusion::logical_expr::expr_rewriter::normalize_col;
use std::sync::Arc;
use tracing::debug;

pub struct CustomOptimizer {
    config: OptimizerConfig,
}

impl CustomOptimizer {
    pub fn new(config: &OptimizerConfig) -> Self {
        Self {
            config: config.clone(),
        }
    }

    fn try_push_filter_down(
        &self,
        filter: &Filter,
    ) -> Result<Option<Transformed<LogicalPlan>>> {
        if !self.config.enable_filter_pushdown {
            return Ok(None);
        }

        let input = &filter.input;
        let predicate = &filter.predicate;

        match input.as_ref() {
            LogicalPlan::Projection(proj) => {
                let new_predicate = self.rewrite_predicate_for_projection(
                    predicate,
                    &proj.expr,
                    &proj.input.schema(),
                )?;
                
                if let Some(new_pred) = new_predicate {
                    let new_filter = LogicalPlan::Filter(Filter::try_new(
                        new_pred,
                        proj.input.clone(),
                    )?);
                    
                    let new_proj = LogicalPlan::Projection(Projection::try_new(
                        proj.expr.clone(),
                        Arc::new(new_filter),
                    )?);
                    
                    return Ok(Some(Transformed::Yes(new_proj)));
                }
            }
            LogicalPlan::TableScan(scan) => {
                let pushdown_predicates = self.extract_pushdown_predicates(
                    predicate,
                    &scan.projection,
                )?;
                
                if !pushdown_predicates.is_empty() {
                    debug!("Pushing down {} predicates to TableScan", pushdown_predicates.len());
                }
            }
            _ => {}
        }

        Ok(None)
    }

    fn rewrite_predicate_for_projection(
        &self,
        predicate: &Expr,
        proj_exprs: &[Expr],
        input_schema: &datafusion::common::DFSchema,
    ) -> Result<Option<Expr>> {
        let mut can_rewrite = true;
        let rewritten = predicate.clone().transform(&|e| {
            if let Expr::Column(c) = e {
                for (i, expr) in proj_exprs.iter().enumerate() {
                    if expr.display_name()? == c.name {
                        if let Expr::Column(_) = expr {
                            return Ok(Transformed::Yes(expr.clone()));
                        } else {
                            can_rewrite = false;
                        }
                    }
                }
            }
            Ok(Transformed::No(e))
        })?;

        if can_rewrite {
            Ok(Some(rewritten))
        } else {
            Ok(None)
        }
    }

    fn extract_pushdown_predicates(
        &self,
        predicate: &Expr,
        projection: &Option<Vec<usize>>,
    ) -> Result<Vec<Expr>> {
        let mut predicates = Vec::new();
        
        if let Expr::BinaryExpr(binary) = predicate {
            if binary.op == Operator::And {
                predicates.extend(self.extract_pushdown_predicates(&binary.left, projection)?);
                predicates.extend(self.extract_pushdown_predicates(&binary.right, projection)?);
            } else {
                predicates.push(predicate.clone());
            }
        } else {
            predicates.push(predicate.clone());
        }

        Ok(predicates)
    }

    fn try_constant_folding(
        &self,
        plan: &LogicalPlan,
    ) -> Result<Option<Transformed<LogicalPlan>>> {
        if !self.config.enable_constant_folding {
            return Ok(None);
        }

        let new_plan = plan.map_children(|child| {
            let transformed = match child.as_ref() {
                LogicalPlan::Filter(filter) => {
                    let folded_predicate = self.fold_constant_expr(&filter.predicate)?;
                    if folded_predicate != *filter.predicate {
                        let new_filter = LogicalPlan::Filter(Filter::try_new(
                            folded_predicate,
                            filter.input.clone(),
                        )?);
                        return Ok(Transformed::Yes(new_filter));
                    }
                }
                LogicalPlan::Projection(proj) => {
                    let mut new_exprs = Vec::new();
                    let mut changed = false;
                    for expr in &proj.expr {
                        let folded = self.fold_constant_expr(expr)?;
                        if folded != *expr {
                            changed = true;
                        }
                        new_exprs.push(folded);
                    }
                    if changed {
                        let new_proj = LogicalPlan::Projection(Projection::try_new(
                            new_exprs,
                            proj.input.clone(),
                        )?);
                        return Ok(Transformed::Yes(new_proj));
                    }
                }
                _ => {}
            };
            Ok(Transformed::No(child))
        })?;

        Ok(Some(new_plan))
    }

    fn fold_constant_expr(&self, expr: &Expr) -> Result<Expr> {
        expr.clone().transform(&|e| {
            match e {
                Expr::Literal(_) => Ok(Transformed::No(e)),
                Expr::BinaryExpr(ref binary) => {
                    if let (Expr::Literal(left_val), Expr::Literal(right_val)) = 
                        (&*binary.left, &*binary.right) {
                        let result = self.evaluate_constant_binary(
                            left_val,
                            right_val,
                            &binary.op,
                        )?;
                        return Ok(Transformed::Yes(lit(result)));
                    }
                    Ok(Transformed::No(e))
                }
                Expr::Cast(cast) => {
                    if let Expr::Literal(val) = &*cast.expr {
                        let result = self.cast_constant(val, &cast.data_type)?;
                        return Ok(Transformed::Yes(lit(result)));
                    }
                    Ok(Transformed::No(e))
                }
                _ => Ok(Transformed::No(e)),
            }
        })
    }

    fn evaluate_constant_binary(
        &self,
        _left: &datafusion::scalar::ScalarValue,
        _right: &datafusion::scalar::ScalarValue,
        _op: &Operator,
    ) -> Result<datafusion::scalar::ScalarValue> {
        unimplemented!()
    }

    fn cast_constant(
        &self,
        _val: &datafusion::scalar::ScalarValue,
        _target_type: &arrow::datatypes::DataType,
    ) -> Result<datafusion::scalar::ScalarValue> {
        unimplemented!()
    }

    fn try_join_reordering(
        &self,
        plan: &LogicalPlan,
    ) -> Result<Option<Transformed<LogicalPlan>>> {
        if !self.config.enable_join_reordering {
            return Ok(None);
        }

        Ok(None)
    }

    fn try_common_subexpression_elimination(
        &self,
        plan: &LogicalPlan,
    ) -> Result<Option<Transformed<LogicalPlan>>> {
        if !self.config.enable_common_subexpression_elimination {
            return Ok(None);
        }

        Ok(None)
    }
}

impl OptimizerRule for CustomOptimizer {
    fn optimize(
        &self,
        plan: &LogicalPlan,
        _config: &dyn OptimizerConfig,
    ) -> Result<Option<Transformed<LogicalPlan>>> {
        debug!("Running custom optimizer on plan: {:?}", plan.schema());

        let mut transformed = false;
        let mut result_plan = plan.clone();

        if let LogicalPlan::Filter(filter) = plan {
            if let Some(Transformed::Yes(new_plan)) = self.try_push_filter_down(filter)? {
                result_plan = new_plan;
                transformed = true;
            }
        }

        if let Some(Transformed::Yes(new_plan)) = self.try_constant_folding(plan)? {
            result_plan = new_plan;
            transformed = true;
        }

        if transformed {
            Ok(Some(Transformed::Yes(result_plan)))
        } else {
            Ok(Some(Transformed::No(plan.clone())))
        }
    }

    fn name(&self) -> &str {
        "CustomQueryOptimizer"
    }
}

pub struct RuleBasedOptimizer {
    rules: Vec<Arc<dyn OptimizerRule>>,
    config: OptimizerConfig,
}

impl RuleBasedOptimizer {
    pub fn new(config: OptimizerConfig) -> Self {
        let mut rules = Vec::new();
        
        rules.push(Arc::new(CustomOptimizer::new(&config)));
        
        Self { rules, config }
    }

    pub fn add_rule(&mut self, rule: Arc<dyn OptimizerRule>) {
        self.rules.push(rule);
    }

    pub fn rules(&self) -> &[Arc<dyn OptimizerRule>] {
        &self.rules
    }
}
