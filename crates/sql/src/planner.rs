use qengine_core::error::{QueryEngineError, Result};
use qengine_core::dataframe::DataFrame;
use qengine_datafusion::context::QueryContext;
use datafusion::prelude::*;
use tracing::debug;

pub struct SqlPlanner {
    context: QueryContext,
}

impl SqlPlanner {
    pub fn new(context: QueryContext) -> Self {
        Self { context }
    }

    pub async fn plan_sql(&self, sql: &str) -> Result<DataFrame> {
        debug!("Planning SQL: {}", sql);
        
        let df = self.context.sql(sql).await?;
        
        debug!("Planned SQL successfully");
        Ok(df)
    }

    pub async fn plan_sql_with_optimization(&self, sql: &str) -> Result<DataFrame> {
        debug!("Planning SQL with optimization: {}", sql);
        
        let df = self.plan_sql(sql).await?;
        
        Ok(df)
    }

    pub fn context(&self) -> &QueryContext {
        &self.context
    }
}

#[derive(Debug, Clone)]
pub struct QueryPlan {
    pub logical_plan: String,
    pub physical_plan: Option<String>,
    pub estimated_rows: Option<u64>,
    pub estimated_cost: Option<f64>,
}

impl QueryPlan {
    pub fn new(logical_plan: String) -> Self {
        Self {
            logical_plan,
            physical_plan: None,
            estimated_rows: None,
            estimated_cost: None,
        }
    }

    pub fn with_physical_plan(mut self, physical_plan: String) -> Self {
        self.physical_plan = Some(physical_plan);
        self
    }

    pub fn with_estimated_rows(mut self, rows: u64) -> Self {
        self.estimated_rows = Some(rows);
        self
    }

    pub fn with_estimated_cost(mut self, cost: f64) -> Self {
        self.estimated_cost = Some(cost);
        self
    }
}

pub struct PlanExplainer {
    context: QueryContext,
}

impl PlanExplainer {
    pub fn new(context: QueryContext) -> Self {
        Self { context }
    }

    pub async fn explain(&self, sql: &str, verbose: bool) -> Result<QueryPlan> {
        debug!("Explaining plan for SQL: {}", sql);
        
        let df = self.context.sql(sql).await?;
        
        let logical_plan = format!("{:?}", df.logical_plan());
        
        let mut plan = QueryPlan::new(logical_plan);
        
        if verbose {
            let physical_plan = df.df.create_physical_plan().await?;
            plan = plan.with_physical_plan(format!("{:?}", physical_plan));
        }
        
        Ok(plan)
    }

    pub async fn explain_dataframe(&self, df: &DataFrame, verbose: bool) -> Result<QueryPlan> {
        debug!("Explaining plan for DataFrame");
        
        let logical_plan = format!("{:?}", df.logical_plan());
        
        let mut plan = QueryPlan::new(logical_plan);
        
        if verbose {
            let physical_plan = df.df.create_physical_plan().await?;
            plan = plan.with_physical_plan(format!("{:?}", physical_plan));
        }
        
        Ok(plan)
    }
}
