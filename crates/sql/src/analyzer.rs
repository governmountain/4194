use qengine_core::error::{QueryEngineError, Result};
use qengine_core::schema::Schema;
use sqlparser::ast::*;
use std::collections::HashMap;
use tracing::debug;

#[derive(Debug, Clone)]
pub struct AnalyzedStatement {
    pub parsed: super::parser::ParsedStatement,
    pub tables: Vec<TableReference>,
    pub columns: Vec<ColumnReference>,
    pub output_schema: Option<Schema>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TableReference {
    pub name: String,
    pub alias: Option<String>,
    pub schema: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ColumnReference {
    pub name: String,
    pub table: Option<String>,
}

pub struct SqlAnalyzer {
    catalog: HashMap<String, Schema>,
}

impl SqlAnalyzer {
    pub fn new() -> Self {
        Self {
            catalog: HashMap::new(),
        }
    }

    pub fn register_table(&mut self, name: impl Into<String>, schema: Schema) {
        self.catalog.insert(name.into(), schema);
    }

    pub fn analyze(&self, parsed: &super::parser::ParsedStatement) -> Result<AnalyzedStatement> {
        debug!("Analyzing statement: {:?}", parsed.statement_type);
        
        let (tables, columns, output_schema) = match &parsed.ast {
            Statement::Query(query) => self.analyze_query(query)?,
            Statement::Insert { .. } => self.analyze_insert(&parsed.ast)?,
            Statement::Update { .. } => self.analyze_update(&parsed.ast)?,
            Statement::Delete { .. } => self.analyze_delete(&parsed.ast)?,
            Statement::CreateTable { .. } => self.analyze_create_table(&parsed.ast)?,
            Statement::Drop { .. } => self.analyze_drop(&parsed.ast)?,
            _ => (Vec::new(), Vec::new(), None),
        };

        Ok(AnalyzedStatement {
            parsed: parsed.clone(),
            tables,
            columns,
            output_schema,
        })
    }

    fn analyze_query(&self, query: &Query) -> Result<(Vec<TableReference>, Vec<ColumnReference>, Option<Schema>)> {
        let mut tables = Vec::new();
        let mut columns = Vec::new();

        match &*query.body {
            SetExpr::Select(select) => {
                if let Some(from) = &select.from {
                    for table in from {
                        let table_ref = self.extract_table_reference(&table.relation)?;
                        tables.push(table_ref);
                    }
                }

                for item in &select.projection {
                    let cols = self.extract_columns_from_select_item(item)?;
                    columns.extend(cols);
                }

                if let Some(selection) = &select.selection {
                    let cols = self.extract_columns_from_expr(selection)?;
                    columns.extend(cols);
                }
            }
            _ => {}
        }

        Ok((tables, columns, None))
    }

    fn analyze_insert(
        &self,
        _stmt: &Statement,
    ) -> Result<(Vec<TableReference>, Vec<ColumnReference>, Option<Schema>)> {
        Ok((Vec::new(), Vec::new(), None))
    }

    fn analyze_update(
        &self,
        _stmt: &Statement,
    ) -> Result<(Vec<TableReference>, Vec<ColumnReference>, Option<Schema>)> {
        Ok((Vec::new(), Vec::new(), None))
    }

    fn analyze_delete(
        &self,
        _stmt: &Statement,
    ) -> Result<(Vec<TableReference>, Vec<ColumnReference>, Option<Schema>)> {
        Ok((Vec::new(), Vec::new(), None))
    }

    fn analyze_create_table(
        &self,
        _stmt: &Statement,
    ) -> Result<(Vec<TableReference>, Vec<ColumnReference>, Option<Schema>)> {
        Ok((Vec::new(), Vec::new(), None))
    }

    fn analyze_drop(
        &self,
        _stmt: &Statement,
    ) -> Result<(Vec<TableReference>, Vec<ColumnReference>, Option<Schema>)> {
        Ok((Vec::new(), Vec::new(), None))
    }

    fn extract_table_reference(&self, relation: &TableFactor) -> Result<TableReference> {
        match relation {
            TableFactor::Table { name, alias, .. } => {
                let (schema, table_name) = match name.0.as_slice() {
                    [schema, table] => (Some(schema.value.clone()), table.value.clone()),
                    [table] => (None, table.value.clone()),
                    _ => return Err(QueryEngineError::SchemaError(format!("Invalid table name: {:?}", name))),
                };

                let alias = alias.as_ref().map(|a| a.name.value.clone());

                Ok(TableReference {
                    name: table_name,
                    alias,
                    schema,
                })
            }
            _ => Err(QueryEngineError::NotImplemented(format!(
                "Unsupported table factor: {:?}",
                relation
            ))),
        }
    }

    fn extract_columns_from_select_item(
        &self,
        item: &SelectItem,
    ) -> Result<Vec<ColumnReference>> {
        let columns = match item {
            SelectItem::UnnamedExpr(expr) => self.extract_columns_from_expr(expr)?,
            SelectItem::ExprWithAlias { expr, .. } => self.extract_columns_from_expr(expr)?,
            SelectItem::Wildcard(_) => Vec::new(),
            SelectItem::QualifiedWildcard(_, _) => Vec::new(),
        };
        Ok(columns)
    }

    fn extract_columns_from_expr(&self, expr: &Expr) -> Result<Vec<ColumnReference>> {
        let mut columns = Vec::new();
        
        match expr {
            Expr::Identifier(ident) => {
                columns.push(ColumnReference {
                    name: ident.value.clone(),
                    table: None,
                });
            }
            Expr::CompoundIdentifier(idents) => {
                if idents.len() >= 2 {
                    columns.push(ColumnReference {
                        name: idents[1].value.clone(),
                        table: Some(idents[0].value.clone()),
                    });
                } else if !idents.is_empty() {
                    columns.push(ColumnReference {
                        name: idents[0].value.clone(),
                        table: None,
                    });
                }
            }
            Expr::BinaryExpr(binary) => {
                columns.extend(self.extract_columns_from_expr(&binary.left)?);
                columns.extend(self.extract_columns_from_expr(&binary.right)?);
            }
            Expr::UnaryExpr { expr, .. } => {
                columns.extend(self.extract_columns_from_expr(expr)?);
            }
            Expr::Nested(expr) => {
                columns.extend(self.extract_columns_from_expr(expr)?);
            }
            Expr::Cast { expr, .. } => {
                columns.extend(self.extract_columns_from_expr(expr)?);
            }
            Expr::Function(func) => {
                for arg in &func.args {
                    if let FunctionArg::Unnamed(FunctionArgExpr::Expr(expr)) = arg {
                        columns.extend(self.extract_columns_from_expr(expr)?);
                    }
                }
            }
            Expr::Case { operand, conditions, results, else_result } => {
                if let Some(operand) = operand {
                    columns.extend(self.extract_columns_from_expr(operand)?);
                }
                for cond in conditions {
                    columns.extend(self.extract_columns_from_expr(cond)?);
                }
                for res in results {
                    columns.extend(self.extract_columns_from_expr(res)?);
                }
                if let Some(else_res) = else_result {
                    columns.extend(self.extract_columns_from_expr(else_res)?);
                }
            }
            _ => {}
        }

        Ok(columns)
    }
}

impl Default for SqlAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}
