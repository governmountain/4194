//! 基本使用示例
//! 
//! 展示查询引擎的基本功能：
//! - 会话上下文创建
//! - DataFrame Lazy API 使用
//! - SQL 查询
//! - 多模式类型

use qengine_core::types::*;
use qengine_core::values::*;
use qengine_datafusion::context::QueryContext;
use qengine_datafusion::execution::ExecutionEngine;
use datafusion::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("================================================");
    println!("  分布式查询引擎 - 基本使用示例");
    println!("================================================");
    
    // 1. 创建会话上下文
    println!("\n1. 创建会话上下文...");
    let ctx = QueryContext::new();
    let engine = ExecutionEngine::new(ctx.clone());
    
    println!("   ✓ 会话上下文创建成功");
    println!("   - 目标分区数: {}", ctx.config().execution.target_partitions);
    println!("   - 批处理大小: {}", ctx.config().execution.batch_size);
    
    // 2. 多模式类型示例
    println!("\n2. 多模式类型示例...");
    
    // 图像类型
    let image_info = ImageInfo {
        width: 1920,
        height: 1080,
        channels: 3,
        bit_depth: 8,
        format: ImageFormat::JPEG,
        color_space: Some(ColorSpace::RGB),
        orientation: None,
    };
    let image_type = DataType::Image(Some(image_info.clone()));
    println!("   - 图像类型: {:?}", image_type);
    println!("     宽度: {}, 高度: {}, 通道: {}, 格式: {:?}", 
        image_info.width, image_info.height, image_info.channels, image_info.format);
    
    // URL 类型
    let url_value = UrlValue::new("s3://bucket/images/product.jpg");
    println!("   - URL 类型: {:?}", url_value.url);
    println!("     是否远程: {}", url_value.is_remote());
    println!("     Scheme: {:?}", url_value.scheme());
    
    // 嵌入向量类型
    let embedding = EmbeddingValue::new(vec![0.1, 0.2, 0.3, 0.4, 0.5])
        .with_model("text-embedding-ada-002", Some("v1"))
        .with_distance_metric(EmbeddingDistanceMetric::Cosine);
    
    let other = EmbeddingValue::new(vec![0.15, 0.25, 0.35, 0.45, 0.55]);
    let similarity = embedding.cosine_similarity(&other).unwrap_or(0.0);
    println!("   - 嵌入向量维度: {}", embedding.dimension());
    println!("   - 余弦相似度: {:.4}", similarity);
    
    // 3. Schema 示例
    println!("\n3. Schema 示例...");
    
    let fields = vec![
        Field::new("id", DataType::Int64, false),
        Field::new("name", DataType::Utf8, false),
        Field::new("age", DataType::Int32, true),
        Field::new("salary", DataType::Decimal128(18, 2), true),
        Field::new("profile_image", DataType::Image(None), true),
        Field::new("resume_url", DataType::Url(None), true),
        Field::new("features", DataType::Embedding(None), true),
    ];
    
    let schema = Schema::new(fields);
    println!("   ✓ Schema 创建成功");
    println!("   - 字段数量: {}", schema.len());
    println!("   - 字段名: {:?}", schema.fields().iter().map(|f| &f.name).collect::<Vec<_>>());
    
    // 4. 类型检查
    println!("\n4. 多模式类型检查...");
    
    let types = [
        DataType::Image(None),
        DataType::Url(None),
        DataType::Tensor(None),
        DataType::Embedding(None),
        DataType::Int64,
        DataType::Utf8,
    ];
    
    for dt in &types {
        println!("   - {:?} => is_multimodal: {}, multimodal_type: {:?}",
            dt,
            dt.is_multimodal(),
            dt.multimodal_type()
        );
    }
    
    // 5. Arrow 类型转换示例
    println!("\n5. Arrow 类型转换示例...");
    
    let image_field = Field::image(
        "product_image",
        Some(image_info),
        true,
    );
    
    let arrow_field: arrow::datatypes::Field = image_field.clone().into();
    println!("   - 扩展类型名: {:?}", arrow_field.extension_type_name());
    println!("   - 存储类型: {:?}", arrow_field.data_type());
    
    // 转换回来
    let restored_field: Field = arrow_field.into();
    println!("   - 恢复后的类型: {:?}", restored_field.data_type);
    
    println!("\n================================================");
    println!("  示例运行完成！");
    println!("================================================");
    
    Ok(())
}
