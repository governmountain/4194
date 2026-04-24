# 分布式查询引擎 - 示例说明

## 项目概览

这是一个使用 Rust 实现的分布式查询引擎，具有以下核心特性：

```
┌─────────────────────────────────────────────────────────────────────────┐
│                           分布式查询引擎架构                                │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│  ┌──────────────────┐    ┌──────────────────┐    ┌──────────────────┐  │
│  │   Python API     │    │     SQL API      │    │  DataFrame API   │  │
│  │  (PyO3 Bindings) │    │  (SQL Parser)    │    │   (Lazy API)     │  │
│  └──────────────────┘    └──────────────────┘    └──────────────────┘  │
│           │                        │                        │            │
│           └────────────────────────┼────────────────────────┘            │
│                                    ▼                                     │
│                    ┌──────────────────────────┐                          │
│                    │     查询优化器            │                          │
│                    │  ┌────────────────────┐  │                          │
│                    │  │ • 过滤器下推        │  │                          │
│                    │  │ • 谓词下推          │  │                          │
│                    │  │ • 投影下推          │  │                          │
│                    │  │ • 常量折叠          │  │                          │
│                    │  │ • 连接重排序        │  │                          │
│                    │  │ • CSE 消除          │  │                          │
│                    │  └────────────────────┘  │                          │
│                    └──────────────────────────┘                          │
│                                    │                                     │
│                                    ▼                                     │
│                    ┌──────────────────────────┐                          │
│                    │      执行引擎            │                          │
│                    │  ┌────────────────────┐  │                          │
│                    │  │ • 逻辑计划 → 物理计划 │  │                          │
│                    │  │ • 向量化执行         │  │                          │
│                    │  │ • 批处理            │  │                          │
│                    │  └────────────────────┘  │                          │
│                    └──────────────────────────┘                          │
│                                    │                                     │
│                    ┌───────────────┴───────────────┐                    │
│                    ▼                               ▼                    │
│           ┌────────────────┐            ┌────────────────┐             │
│           │  本地执行模式    │            │  分布式执行模式  │             │
│           │  (单节点)       │            │  (多节点)       │             │
│           └────────────────┘            └────────────────┘             │
│                                                    │                       │
│                                    ┌───────────────┼───────────────┐     │
│                                    ▼               ▼               ▼     │
│                             ┌──────────┐    ┌──────────┐    ┌──────────┐│
│                             │ 协调器    │    │ 执行器 1  │    │ 执行器 2  ││
│                             │ (Coordinator) │    │ (Executor)│    │ (Executor)││
│                             └──────────┘    └──────────┘    └──────────┘│
│                                                                          │
└─────────────────────────────────────────────────────────────────────────┘
```

## 模块结构

### 1. `crates/core/` - 核心模块

**数据类型系统 (`types.rs`)**
- 标准 SQL 类型: Null, Boolean, Int8/16/32/64, UInt8/16/32/64, Float16/32/64
- 日期时间类型: Timestamp, Date32/64, Time32/64, Duration, Interval
- 复杂类型: List, LargeList, FixedSizeList, Struct, Union, Dictionary, Map, Decimal

**多模式类型扩展 (`multimodal.rs`)**
```rust
// 图像类型
ImageFormat::JPEG | PNG | GIF | BMP | TIFF | WebP | AVIF | HEIC
ImageInfo { width, height, channels, bit_depth, format, color_space }

// URL 类型
UrlScheme::Http | Https | Ftp | File | S3 | Gcs | AzureBlob
UrlInfo { scheme, host, port, path, query, fragment }

// 张量类型
TensorDataType::Bool | UInt8/16/32/64 | Int8/16/32/64 | Float16/32/64 | BFloat16
TensorInfo { shape, data_type, strides, layout }

// 嵌入向量
EmbeddingInfo { dimension, model_name, model_version, distance_metric }
EmbeddingDistanceMetric::Cosine | Euclidean | Manhattan | DotProduct | Hamming

// 其他多模式类型
Audio (WAV, MP3, FLAC, AAC, OGG, Opus)
Video (MP4, AVI, MKV, MOV, WebM)
PointCloud
Geometry (Point, LineString, Polygon, etc.)
Document (PDF, Word, Excel, HTML, JSON, etc.)
```

**值类型 (`values.rs`)**
- `ImageValue`: 图像数据 + 元数据
- `UrlValue`: URL 字符串 + 解析信息 + 缓存
- `TensorValue`: 张量字节数据 + 形状 + 数据类型
- `EmbeddingValue`: 向量嵌入 + 相似度计算
  - `cosine_similarity()`: 余弦相似度
  - `euclidean_distance()`: 欧氏距离
  - `dot_product()`: 点积
  - `normalize()`: 归一化

### 2. `crates/datafusion/` - 查询引擎核心

**会话上下文 (`context.rs`)**
```rust
let ctx = QueryContext::new();

// 读取数据
let df = ctx.read_parquet("data.parquet").await?;
let df = ctx.read_csv("data.csv").await?;
let df = ctx.read_json("data.json").await?;

// SQL 查询
let df = ctx.sql("SELECT * FROM employees WHERE age > 30").await?;
```

**查询优化器 (`optimizer.rs`)**
- 自定义优化规则
- 过滤器下推
- 常量折叠
- 可扩展的规则系统

**执行引擎 (`execution.rs`)**
- 物理计划执行
- 流式结果
- 查询解释

### 3. `crates/sql/` - SQL 层

**SQL 解析 (`parser.rs`)**
- 基于 sqlparser 的 SQL 解析
- 支持多种方言
- 语句分类 (SELECT, INSERT, UPDATE, DELETE, CREATE, DROP 等)

**SQL 分析 (`analyzer.rs`)**
- 表引用分析
- 列引用分析
- 语义验证

**SQL 计划 (`planner.rs`)**
- SQL 到 DataFrame 转换
- 执行计划解释

### 4. `crates/python/` - Python 绑定

**PyO3 扩展模块**
```python
import qengine

# 创建会话上下文
ctx = qengine.PySessionContext()

# 读取数据
df = ctx.read_parquet("data.parquet")
df = ctx.read_csv("data.csv")

# DataFrame API (Lazy 执行)
result = (
    df
    .filter("age >= 30")
    .select_columns(["id", "name", "salary"])
    .aggregate(["department"], ["count(*)", "avg(salary)"])
    .sort(["avg(salary)"], ascending=False)
    .limit(10)
)

# 触发执行
result.show()          # 打印结果
table = result.collect()  # 返回 PyArrow Table
result.explain()       # 查看执行计划

# SQL 查询
df = ctx.sql("""
    SELECT department, count(*) as cnt
    FROM employees
    GROUP BY department
    ORDER BY cnt DESC
""")
```

### 5. `crates/iceberg/` - Iceberg 集成

**Iceberg 类型系统 (`types.rs`)**
- 完整的 Iceberg 规范实现
- Schema, PartitionSpec, SortOrder
- Snapshot, Manifest, DataFile

**Iceberg 目录 (`catalog.rs`)**
```rust
use qengine_iceberg::catalog::*;

// 创建内存目录
let catalog = InMemoryIcebergCatalog::new("default");

// 列出命名空间
let namespaces = catalog.list_namespaces().await?;

// 创建表
let table = catalog.create_table(
    &TableIdentifier::with_namespace("db", "employees"),
    schema,
    Some(partition_spec),
    Some(sort_order),
    Some("s3://bucket/warehouse/db/employees"),
    Some(properties),
).await?;

// 加载表
let table = catalog.load_table(&identifier).await?;
```

**Iceberg 表提供器 (`provider.rs`)**
- DataFusion TableProvider 实现
- 支持过滤下推
- 谓词下推到存储
- 快照扫描

**存储后端 (`storage.rs`)**
```rust
use qengine_iceberg::storage::*;

// 本地文件系统
let storage = LocalStorage::new("/data/warehouse");

// 内存存储
let storage = MemoryStorage::new();

// 支持的存储后端:
// - LocalFileSystem: 本地文件
// - S3: AWS S3
// - Azure: Azure Blob Storage
// - GCS: Google Cloud Storage
```

### 6. `crates/distributed/` - 分布式执行

**协调器 (`coordinator.rs`)**
- 查询调度
- 任务分配
- 状态管理
- 执行器注册

**执行器 (`executor.rs`)**
- 任务执行
- 心跳上报
- 状态汇报

**调度器 (`scheduler.rs`)**
- 任务队列管理
- 基于负载的调度
- 任务优先级

**消息协议 (`messages.rs`)**
```rust
// 协调器消息
CoordinatorMessage::Heartbeat(HeartbeatRequest)
CoordinatorMessage::RegisterExecutor(RegisterExecutorRequest)
CoordinatorMessage::SubmitTask(SubmitTaskRequest)
CoordinatorMessage::SubmitQuery(SubmitQueryRequest)

// 执行器消息
ExecutorMessage::TaskComplete(TaskCompleteNotification)
ExecutorMessage::TaskFailed(TaskFailedNotification)
ExecutorMessage::HeartbeatResponse(HeartbeatResponse)
```

**服务发现 (`discovery.rs`)**
- 执行器发现
- 健康检查
- 内存实现

## 多模式类型示例

### Rust 示例

```rust
use qengine_core::types::*;
use qengine_core::values::*;

// 1. 图像类型
let image_info = ImageInfo {
    width: 1920,
    height: 1080,
    channels: 3,
    bit_depth: 8,
    format: ImageFormat::JPEG,
    color_space: Some(ColorSpace::RGB),
    orientation: None,
};

let image_field = Field::image(
    "product_image",
    Some(image_info),
    true,
);

// 2. URL 类型
let url = UrlValue::new("s3://bucket/images/product.jpg");
assert!(url.is_remote());
assert!(matches!(url.scheme(), UrlScheme::S3));

// 3. 嵌入向量
let embedding = EmbeddingValue::new(vec![0.1, 0.2, 0.3, 0.4, 0.5])
    .with_model("text-embedding-ada-002", Some("v1"))
    .with_distance_metric(EmbeddingDistanceMetric::Cosine);

let other = EmbeddingValue::new(vec![0.15, 0.25, 0.35, 0.45, 0.55]);

// 相似度计算
let cosine = embedding.cosine_similarity(&other);  // ~0.998
let euclidean = embedding.euclidean_distance(&other);  // ~0.1118
let dot = embedding.dot(&other);  // 0.6875

// 4. 张量
let tensor = TensorValue::from_f32(
    &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
    vec![2, 3],  // 形状: 2x3
);

assert_eq!(tensor.rank(), 2);
assert_eq!(tensor.num_elements(), 6);
```

### SQL 示例

```sql
-- 创建包含多模式字段的表
CREATE TABLE products (
    id BIGINT,
    name VARCHAR,
    price DECIMAL(18, 2),
    
    -- 图像字段
    main_image IMAGE,
    thumbnail_image IMAGE,
    
    -- URL 字段
    product_url URL,
    image_s3_url URL,
    
    -- 嵌入向量字段
    name_embedding EMBEDDING(768),
    description_embedding EMBEDDING(768),
    image_embedding EMBEDDING(512),
    
    -- 文档字段
    specification DOCUMENT,
    manual DOCUMENT,
    
    -- 张量字段
    features TENSOR,
    
    -- 地理字段
    location GEOMETRY
);

-- 向量相似度搜索
SELECT 
    id,
    name,
    price,
    cosine_similarity(name_embedding, query_embedding) AS similarity
FROM products
WHERE 
    cosine_similarity(name_embedding, query_embedding) > 0.8
    AND image_width(main_image) >= 1024
    AND url_scheme(product_url) = 'https'
ORDER BY similarity DESC
LIMIT 10;

-- 多字段组合相似度
SELECT 
    id,
    name,
    (
        cosine_similarity(name_embedding, query_name) * 0.4 +
        cosine_similarity(description_embedding, query_desc) * 0.3 +
        cosine_similarity(image_embedding, query_image) * 0.3
    ) AS combined_similarity
FROM products
ORDER BY combined_similarity DESC
LIMIT 20;
```

## 编译和运行

### 前提条件

```bash
# 安装 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 安装 Python 开发依赖 (用于 Python 绑定)
pip install maturin
```

### 编译

```bash
# 编译所有模块
cargo build --release

# 编译 Python 扩展
cd crates/python
maturin develop --release
```

### 运行示例

```bash
# 运行基本示例
cargo run --example basic_usage

# 运行 SQL 示例
cargo run --example sql_queries
```

## 架构特性

### 查询优化器

```
┌──────────────────────────────────────────────────────────────┐
│                        查询优化流程                             │
├──────────────────────────────────────────────────────────────┤
│                                                              │
│  SQL / DataFrame API                                         │
│       │                                                      │
│       ▼                                                      │
│  ┌──────────────┐                                            │
│  │ 逻辑计划生成  │                                            │
│  └──────────────┘                                            │
│       │                                                      │
│       ▼                                                      │
│  ┌──────────────────────────────────────────────────┐       │
│  │              基于规则的优化 (RBO)                  │       │
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐         │       │
│  │  │ 过滤器下推 │ │ 投影下推  │ │ 常量折叠  │         │       │
│  │  └──────────┘ └──────────┘ └──────────┘         │       │
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐         │       │
│  │  │ 连接重排序 │ │ CSE 消除 │ │ 过滤器合并│         │       │
│  │  └──────────┘ └──────────┘ └──────────┘         │       │
│  └──────────────────────────────────────────────────┘       │
│       │                                                      │
│       ▼                                                      │
│  ┌──────────────────────────────────────────────────┐       │
│  │              基于成本的优化 (CBO)                  │       │
│  │  ┌────────────────────────────────────────────┐  │       │
│  │  │ • 表统计信息 (行数、分布、NULL 比例)         │  │       │
│  │  │ • 列统计信息 (最小值、最大值、NDV、直方图)    │  │       │
│  │  │ • 连接顺序选择 (动态规划)                    │  │       │
│  │  │ • 连接算法选择 (Hash Join / Sort Merge)     │  │       │
│  │  └────────────────────────────────────────────┘  │       │
│  └──────────────────────────────────────────────────┘       │
│       │                                                      │
│       ▼                                                      │
│  ┌──────────────┐                                            │
│  │ 物理计划生成  │                                            │
│  └──────────────┘                                            │
│       │                                                      │
│       ▼                                                      │
│  执行引擎                                                      │
│                                                              │
└──────────────────────────────────────────────────────────────┘
```

### 向量化执行

```
┌──────────────────────────────────────────────────────────────┐
│                        向量化执行模型                          │
├──────────────────────────────────────────────────────────────┤
│                                                              │
│  传统执行模型 (逐行):                                          │
│  ┌──────────────────────────────────────────────────────┐   │
│  │  for row in rows:                                      │   │
│  │      a = row.column_a                                  │   │
│  │      b = row.column_b                                  │   │
│  │      result = a + b                                    │   │
│  │      output(result)                                     │   │
│  └──────────────────────────────────────────────────────┘   │
│       • 每次处理一行                                           │
│       • 大量虚拟函数调用                                        │
│       • CPU 缓存命中率低                                       │
│                                                              │
│  向量化执行模型 (批量):                                         │
│  ┌──────────────────────────────────────────────────────┐   │
│  │  let batch_size = 8192                                 │   │
│  │  for batch in batches:                                  │   │
│  │      a_array = batch.column_a.array()                  │   │
│  │      b_array = batch.column_b.array()                  │   │
│  │      result_array = vectorized_add(a_array, b_array)   │   │
│  │      output(result_array)                                │   │
│  └──────────────────────────────────────────────────────┘   │
│       • 每次处理一批 (如 8192 行)                              │
│       • SIMD 指令优化                                          │
│       • CPU 缓存友好                                           │
│       • 减少虚拟函数调用                                        │
│                                                              │
│  性能对比:                                                    │
│  ┌──────────────────────────────────────────────────────┐   │
│  │  传统模型:  ~10-100 百万行/秒                          │   │
│  │  向量化:   ~100-1000 百万行/秒                        │   │
│  │  (取决于操作复杂度)                                     │   │
│  └──────────────────────────────────────────────────────┘   │
│                                                              │
└──────────────────────────────────────────────────────────────┘
```

## 下一步

1. **安装 Rust 环境** 后运行 `cargo build` 编译项目
2. **查看示例代码** 在 `examples/` 目录下
3. **扩展功能** 可以添加更多优化规则、存储后端、数据源支持
4. **生产部署** 配置分布式执行模式
```
