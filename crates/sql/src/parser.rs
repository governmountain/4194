use qengine_core::error::{QueryEngineError, Result};
use sqlparser::ast::Statement;
use sqlparser::dialect::{Dialect, GenericDialect};
use sqlparser::parser::Parser;
use tracing::debug;

#[derive(Debug, Clone)]
pub struct ParsedStatement {
    pub raw: String,
    pub ast: Statement,
    pub statement_type: StatementType,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatementType {
    Select,
    Insert,
    Update,
    Delete,
    CreateTable,
    DropTable,
    CreateSchema,
    DropSchema,
    CreateIndex,
    DropIndex,
    Show,
    Explain,
    Other,
}

pub struct SqlParser {
    dialect: Box<dyn Dialect + Send + Sync>,
}

impl SqlParser {
    pub fn new() -> Self {
        Self::with_dialect(Box::new(GenericDialect {}))
    }

    pub fn with_dialect(dialect: Box<dyn Dialect + Send + Sync>) -> Self {
        Self { dialect }
    }

    pub fn parse(&self, sql: &str) -> Result<Vec<ParsedStatement>> {
        debug!("Parsing SQL: {}", sql);
        
        let statements = Parser::parse_sql(self.dialect.as_ref(), sql)
            .map_err(QueryEngineError::SqlParserError)?;
        
        let parsed: Vec<ParsedStatement> = statements.into_iter()
            .map(|ast| {
                let statement_type = Self::classify_statement(&ast);
                ParsedStatement {
                    raw: ast.to_string(),
                    ast,
                    statement_type,
                }
            })
            .collect();
        
        debug!("Parsed {} statements", parsed.len());
        Ok(parsed)
    }

    pub fn parse_one(&self, sql: &str) -> Result<ParsedStatement> {
        let mut statements = self.parse(sql)?;
        if statements.len() != 1 {
            return Err(QueryEngineError::SqlParserError(
                sqlparser::parser::ParserError::ParserError(format!(
                    "Expected 1 statement, got {}",
                    statements.len()
                )),
            ));
        }
        Ok(statements.remove(0))
    }

    fn classify_statement(stmt: &Statement) -> StatementType {
        match stmt {
            Statement::Query(_) => StatementType::Select,
            Statement::Insert { .. } => StatementType::Insert,
            Statement::Update { .. } => StatementType::Update,
            Statement::Delete { .. } => StatementType::Delete,
            Statement::CreateTable { .. } => StatementType::CreateTable,
            Statement::Drop { .. } => StatementType::DropTable,
            Statement::CreateSchema { .. } => StatementType::CreateSchema,
            Statement::CreateIndex { .. } => StatementType::CreateIndex,
            Statement::ShowVariable { .. } | Statement::ShowColumns { .. } | 
            Statement::ShowTables { .. } => StatementType::Show,
            Statement::Explain { .. } => StatementType::Explain,
            _ => StatementType::Other,
        }
    }
}

impl Default for SqlParser {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct SqlExpression {
    pub raw: String,
    pub ast: sqlparser::ast::Expr,
}

impl SqlExpression {
    pub fn parse(expr: &str) -> Result<Self> {
        let parser = SqlParser::new();
        let sql = format!("SELECT {}", expr);
        let parsed = parser.parse_one(&sql)?;
        
        if let Statement::Query(query) = parsed.ast {
            if let sqlparser::ast::SetExpr::Select(select) = *query.body {
                if let Some(expr) = select.projection.first() {
                    if let sqlparser::ast::SelectItem::UnnamedExpr(expr_ast) = expr {
                        return Ok(Self {
                            raw: expr.to_string(),
                            ast: expr_ast.clone(),
                        });
                    }
                }
            }
        }
        
        Err(QueryEngineError::SqlParserError(
            sqlparser::parser::ParserError::ParserError("Failed to parse expression".to_string()),
        ))
    }
}
