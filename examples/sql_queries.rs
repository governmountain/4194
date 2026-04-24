//! SQL 查询示例
//! 
//! 展示 SQL 解析、分析、计划和执行流程

use qengine_core::types::*;
use qengine_datafusion::context::QueryContext;
use qengine_sql::parser::SqlParser;
use qengine_sql::analyzer::SqlAnalyzer;
use datafusion::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("================================================");
    println!("  分布式查询引擎 - SQL 查询示例");
    println!("================================================");
    
    // 1. SQL 解析
    println!("\n1. SQL 解析...");
    
    let parser = SqlParser::new();
    
    let sql = r#"
        SELECT 
            e.id,
            e.name,
            e.age,
            d.department_name,
            COUNT(o.id) as order_count,
            SUM(o.amount) as total_spent
        FROM employees e
        JOIN departments d ON e.department_id = d.id
        LEFT JOIN orders o ON e.id = o.employee_id
        WHERE e.age >= 30 
            AND e.status = 'active'
            AND o.order_date >= '2024-01-01'
        GROUP BY e.id, e.name, e.age, d.department_name
        HAVING COUNT(o.id) >= 5
        ORDER BY total_spent DESC
        LIMIT 100
    "#;
    
    let parsed = parser.parse_one(sql)?;
    println!("   ✓ SQL 解析成功");
    println!("   - 语句类型: {:?}", parsed.statement_type);
    
    // 2. SQL 语义分析
    println!("\n2. SQL 语义分析...");
    
    let mut analyzer = SqlAnalyzer::new();
    
    // 注册一些表元数据用于分析
    let employee_schema = Schema::new(vec![
        Field::new("id", DataType::Int64, false),
        Field::new("name", DataType::Utf8, false),
        Field::new("age", DataType::Int32, true),
        Field::new("department_id", DataType::Int64, true),
        Field::new("status", DataType::Utf8, true),
    ]);
    
    let department_schema = Schema::new(vec![
        Field::new("id", DataType::Int64, false),
        Field::new("department_name", DataType::Utf8, false),
    ]);
    
    let order_schema = Schema::new(vec![
        Field::new("id", DataType::Int64, false),
        Field::new("employee_id", DataType::Int64, true),
        Field::new("amount", DataType::Decimal128(18, 2), true),
        Field::new("order_date", DataType::Date32, true),
    ]);
    
    analyzer.register_table("employees", employee_schema);
    analyzer.register_table("departments", department_schema);
    analyzer.register_table("orders", order_schema);
    
    let analyzed = analyzer.analyze(&parsed)?;
    println!("   ✓ SQL 分析成功");
    println!("   - 引用的表: {:?}", analyzed.tables);
    println!("   - 引用的列: {:?}", analyzed.columns);
    
    // 3. 创建查询上下文并执行
    println!("\n3. 查询上下文执行示例...");
    
    let ctx = QueryContext::new();
    
    // 创建内存表
    println!("   - 创建示例数据...");
    
    // 使用空表作为示例（实际场景中会读取 Parquet/CSV 等）
    let employee_fields = vec![
        Field::new("id", DataType::Int64, false),
        Field::new("name", DataType::Utf8, false),
        Field::new("age", DataType::Int32, true),
        Field::new("salary", DataType::Float64, true),
        Field::new("department", DataType::Utf8, true),
    ];
    let employee_schema = Schema::new(employee_fields);
    
    // 4. 多模式 SQL 示例
    println!("\n4. 多模式 SQL 示例...");
    
    let multimodal_sql = r#"
        SELECT 
            id,
            name,
            profile_image,
            resume_url,
            features,
            description_document
        FROM multimodal_employees
        WHERE cosine_similarity(features, query_vector) > 0.8
            AND image_width(profile_image) >= 1024
            AND url_scheme(resume_url) = 's3'
        ORDER BY cosine_similarity(features, query_vector) DESC
    "#;
    
    let mm_parsed = parser.parse_one(multimodal_sql)?;
    println!("   ✓ 多模式 SQL 解析成功");
    println!("   - 语句类型: {:?}", mm_parsed.statement_type);
    
    // 5. 展示支持的 SQL 语句类型
    println!("\n5. 支持的 SQL 语句类型:");
    
    let sql_examples = [
        ("SELECT", "SELECT * FROM table WHERE condition"),
        ("INSERT", "INSERT INTO table VALUES (1, 'name')"),
        ("UPDATE", "UPDATE table SET name = 'new' WHERE id = 1"),
        ("DELETE", "DELETE FROM table WHERE id = 1"),
        ("CREATE TABLE", "CREATE TABLE table (id INT, name STRING)"),
        ("DROP TABLE", "DROP TABLE IF EXISTS table"),
        ("EXPLAIN", "EXPLAIN SELECT * FROM table"),
    ];
    
    for (stmt_type, example) in &sql_examples {
        match parser.parse_one(example) {
            Ok(parsed) => {
                println!("   ✓ {}: {:?}", stmt_type, parsed.statement_type);
            }
            Err(e) => {
                println!("   ✗ {}: {}", stmt_type, e);
            }
        }
    }
    
    println!("\n================================================");
    println!("  SQL 示例运行完成！");
    println!("================================================");
    
    Ok(())
}
