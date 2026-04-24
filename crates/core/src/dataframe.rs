use crate::error::Result;
use crate::schema::Schema;
use datafusion::dataframe::DataFrame as DfDataFrame;
use datafusion::prelude::*;
use std::sync::Arc;

#[derive(Clone)]
pub struct DataFrame {
    pub(crate) df: DfDataFrame,
}

impl DataFrame {
    pub(crate) fn new(df: DfDataFrame) -> Self {
        Self { df }
    }

    pub fn schema(&self) -> Schema {
        Schema::from(self.df.schema().clone())
    }

    pub fn select_columns(self, columns: &[&str]) -> Result<Self> {
        let df = self.df.select_columns(columns)?;
        Ok(Self::new(df))
    }

    pub fn select(self, exprs: Vec<Expr>) -> Result<Self> {
        let df = self.df.select(exprs)?;
        Ok(Self::new(df))
    }

    pub fn filter(self, predicate: Expr) -> Result<Self> {
        let df = self.df.filter(predicate)?;
        Ok(Self::new(df))
    }

    pub fn aggregate(self, group_by: Vec<Expr>, aggr_expr: Vec<Expr>) -> Result<Self> {
        let df = self.df.aggregate(group_by, aggr_expr)?;
        Ok(Self::new(df))
    }

    pub fn sort(self, exprs: Vec<Expr>) -> Result<Self> {
        let df = self.df.sort(exprs)?;
        Ok(Self::new(df))
    }

    pub fn limit(self, skip: usize, fetch: Option<usize>) -> Result<Self> {
        let df = self.df.limit(skip, fetch)?;
        Ok(Self::new(df))
    }

    pub fn join(
        self,
        right: Self,
        join_type: JoinType,
        left_cols: &[&str],
        right_cols: &[&str],
    ) -> Result<Self> {
        let df = self.df.join(
            right.df,
            join_type,
            left_cols,
            right_cols,
            None,
        )?;
        Ok(Self::new(df))
    }

    pub fn with_column(self, name: impl Into<String>, expr: Expr) -> Result<Self> {
        let df = self.df.with_column(name, expr)?;
        Ok(Self::new(df))
    }

    pub fn with_column_renamed(self, old_name: &str, new_name: &str) -> Result<Self> {
        let df = self.df.with_column_renamed(old_name, new_name)?;
        Ok(Self::new(df))
    }

    pub fn drop_columns(self, columns: &[&str]) -> Result<Self> {
        let df = self.df.drop_columns(columns)?;
        Ok(Self::new(df))
    }

    pub fn distinct(self) -> Result<Self> {
        let df = self.df.distinct()?;
        Ok(Self::new(df))
    }

    pub fn union(self, other: Self) -> Result<Self> {
        let df = self.df.union(other.df)?;
        Ok(Self::new(df))
    }

    pub fn union_distinct(self, other: Self) -> Result<Self> {
        let df = self.df.union_distinct(other.df)?;
        Ok(Self::new(df))
    }

    pub fn intersect(self, other: Self) -> Result<Self> {
        let df = self.df.intersect(other.df)?;
        Ok(Self::new(df))
    }

    pub fn except(self, other: Self) -> Result<Self> {
        let df = self.df.except(other.df)?;
        Ok(Self::new(df))
    }

    pub async fn collect(self) -> Result<Vec<arrow::record_batch::RecordBatch>> {
        let batches = self.df.collect().await?;
        Ok(batches)
    }

    pub async fn show(self) -> Result<()> {
        self.df.show().await?;
        Ok(())
    }

    pub async fn show_limit(self, num_rows: usize) -> Result<()> {
        self.df.show_limit(num_rows).await?;
        Ok(())
    }

    pub fn explain(self, verbose: bool, analyze: bool) -> Result<Self> {
        let df = self.df.explain(verbose, analyze)?;
        Ok(Self::new(df))
    }

    pub fn logical_plan(&self) -> &datafusion::logical_expr::LogicalPlan {
        self.df.logical_plan()
    }

    pub fn into_parts(self) -> DfDataFrame {
        self.df
    }
}

impl std::fmt::Debug for DataFrame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "DataFrame {{ schema: {:?} }}", self.schema())
    }
}
