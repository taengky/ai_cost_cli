use std::collections::HashMap;
use std::fmt;
// 1. สร้าง Enum กำหนดโมเดลที่รองรับ (ป้องกันการพิมพ์ชื่อโมเดลผิด)
enum AiModel {
    ClaudeSonnet46,
    Gpt40,
    Gpt40Mini,
    Gemini25Pro,
    DeepSeekR1,
    // Variant แบบแนบข้อมูล (Struct-like Variant) สำหรับโมเดลกำหนดเอง
    Custom {
        name: String,
        standard_rate: f64,
        cached_rate: f64,
    },
}

impl AiModel {
    // 1. เพิ่ม Parser แปลงชื่อโมเดล (&str) -> Result<AiModel, String>
    fn from_name(input: &str) -> Result<Self, String> {
        // ทำความสะอาดข้อความ: ตัดช่องว่างหัวท้าย และแปลงเป็นตัวพิมพ์เล็กทั้งหมด
        match input.trim().to_lowercase().as_str() {
            "claude-sonnet-4-6" => Ok(AiModel::ClaudeSonnet46),
            "gpt-4.0" => Ok(AiModel::Gpt40),
            "gpt-4.0-mini" => Ok(AiModel::Gpt40Mini),
            "gemini-2.5-pro" => Ok(AiModel::Gemini25Pro),
            "deepseek-r1" => Ok(AiModel::DeepSeekR1),
            // หากไม่ตรงกับโมเดลที่กำหนดไว้ ให้คืนค่า Err พร้อมข้อความแจ้งเตือน
            _ => Err(format!("Unsupport AI model: {}", input)),
        }
    }

    // คืนเรตราคา (standard_rate, cached_rate) ต่อ 1,000 tokens
    fn rates(&self) -> (f64, f64) {
        match self {
            AiModel::ClaudeSonnet46 => (0.003, 0.0015),
            AiModel::Gpt40 => (0.0025, 0.00125),
            AiModel::Gpt40Mini => (0.0015, 0.000075),
            AiModel::Gemini25Pro => (0.00125, 0.0003125),
            AiModel::DeepSeekR1 => (0.00055, 0.00014),
            // แกะข้อมูลที่แนบมากับ Custom Variant ออกมาใช้ตรงๆ
            AiModel::Custom {
                standard_rate,
                cached_rate,
                ..
            } => (*standard_rate, *cached_rate),
        }
    }
}

// 1. Implement Standard Trait `Display` ให้ AiModel
// ทำให้ใช้ `{}` ใน println! ได้โดยตรง ไม่ต้องเรียก .display_name() แล้ว!
impl fmt::Display for AiModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            AiModel::ClaudeSonnet46 => "claude-sonnet-4-6",
            AiModel::Gpt40 => "gpt-40",
            AiModel::Gpt40Mini => "gpt-40-mini",
            AiModel::Gemini25Pro => "gemini-2.5-pro",
            AiModel::DeepSeekR1 => "deepseek-r1",
            AiModel::Custom { name, .. } => name,
        };
        write!(f, "{}", name)
    }
}

// 2. สร้าง Custom Trait กำหนดมาตรฐานการคำนวณค่าใช้จ่าย
trait CostCalculable {
    fn calculate_cost(&self) -> f64;

    // Default Method: ทุก Struct ที่ใช้ Trait นี้จะได้เมธอดแปลงเป็นเงินบาทไปใช้ฟรีๆ!
    fn cost_in_thb(&self, exchange_rate: f64) -> f64 {
        self.calculate_cost() * exchange_rate
    }
}
struct AiUsage {
    model: AiModel,
    input_tokens: u32,
    output_tokens: u32,
    cached_tokens: u32,
}

impl AiUsage {
    // Associated Function: ตัวช่วยสร้างข้อมูลใหม่ (Constructor)
    fn new(model: AiModel, input: u32, output: u32, cached: u32) -> Self {
        Self {
            model,
            input_tokens: input,
            output_tokens: output,
            cached_tokens: cached,
        }
    }
}
// 3. นำ Trait `CostCalculable` มาติดตั้งให้ `AiUsage`
impl CostCalculable for AiUsage {
    fn calculate_cost(&self) -> f64 {
        let (standard_rate, cached_rate) = self.model.rates();
        let standard_tokens = self.input_tokens + self.output_tokens;

        let standard_cost = (standard_tokens as f64 / 1000.0) * standard_rate;
        let cached_cost = (self.cached_tokens as f64 / 1000.0) * cached_rate;

        standard_cost + cached_cost
    }
}

struct VectorDbUsage {
    index_name: String,
    storage_gb: f64,
    price_per_gb: f64,
}

impl CostCalculable for VectorDbUsage {
    fn calculate_cost(&self) -> f64 {
        self.storage_gb * self.price_per_gb
    }
}

struct UsageTracker {
    records: Vec<AiUsage>,
}

impl UsageTracker {
    fn new() -> Self {
        Self {
            records: Vec::new(),
        }
    }

    fn add_record(&mut self, usage: AiUsage) {
        self.records.push(usage);
    }

    fn grand_total_cost(&self) -> f64 {
        let mut total = 0.0;
        for item in &self.records {
            total += item.calculate_cost();
        }
        total
    }

    fn print_summary_by_model(&self) {
        let mut cost_by_model: HashMap<String, f64> = HashMap::new();

        for item in &self.records {
            // ใช้ .to_string() ได้ทันทีเพราะ AiModel มี Trait `Display` แล้ว!
            let model_name = item.model.to_string();
            let entry = cost_by_model.entry(model_name).or_insert(0.0);
            *entry += item.calculate_cost();
        }

        println!("=== Cost Summary by Model ===");
        for (model, cost) in &cost_by_model {
            println!("- {:<18} : ${:.5}", model, cost);
        }
        println!("-----------------");
        println!("Total Requests    : {}", self.records.len());
        println!("Grand Total Cost. : ${:.5}", self.grand_total_cost());
    }

    fn most_expensive_request(&self) -> Option<&AiUsage> {
        if self.records.is_empty() {
            return None;
        }
        let mut max_item = &self.records[0];
        for item in &self.records {
            if item.calculate_cost() > max_item.calculate_cost() {
                max_item = item;
            }
        }

        Some(max_item)
    }
}
fn print_receipt(label: &str, item: &impl CostCalculable) {
    println!(
        "Receipt - {} ${:.5} | ฿{:.2}",
        label,
        item.calculate_cost(),
        item.cost_in_thb(34.5)
    );
}

fn sum_all_costs<T: CostCalculable>(items: &[T]) -> f64 {
    let mut total = 0.0;
    for item in items {
        total += item.calculate_cost();
    }
    total
}

fn main() {
    let mut tracker = UsageTracker::new();

    // จำลองการบันทึกประวัติการใช้งานหลายรายการ
    let sample_logs = [
        ("gemini-2.5-pro", 1500, 350, 500),
        ("claude-sonnet-4-6", 3000, 800, 0),
        ("gemini-2.5-pro", 2200, 600, 1000),
        ("deepseek-r1", 4000, 1200, 500),
    ];

    for (raw_model, input, output, cached) in sample_logs {
        if let Ok(model) = AiModel::from_name(raw_model) {
            tracker.add_record(AiUsage::new(model, input, output, cached));
        }
    }

    tracker.print_summary_by_model();

    if let Some(usage) = tracker.most_expensive_request() {
        println!(
            "Most expensive : {} (${:.5} | ฿{:.2})",
            usage.model,
            usage.calculate_cost(),
            usage.cost_in_thb(34.5)
        )
    }

    let db_usage = VectorDbUsage {
        index_name: "docs-prod".to_string(),
        storage_gb: 2.5,
        price_per_gb: 0.25,
    };

    print_receipt("Vector DB", &db_usage);

    let db_list = vec![
        VectorDbUsage {
            index_name: "docs-prod".to_string(),
            storage_gb: 2.5,
            price_per_gb: 0.25,
        },
        VectorDbUsage {
            index_name: "images-prod".to_string(),
            storage_gb: 10.0,
            price_per_gb: 0.25,
        },
    ];
    let total_db_cost = sum_all_costs(&db_list);
    println!("Total db Cost: {:.5}", total_db_cost);
}
