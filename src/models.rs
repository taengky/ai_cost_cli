use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum AiModel {
    ClaudeSonnet46,
    Gpt40,
    Gpt40Mini,
    Gemini25Pro,
    DeepSeekR1,
    Custom {
        name: String,
        standard_rate: f64,
        cached_rate: f64,
    },
}

impl AiModel {
    // 1. เพิ่ม Parser แปลงชื่อโมเดล (&str) -> Result<AiModel, String>
    pub fn from_name(input: &str) -> Result<Self, String> {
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
pub trait CostCalculable {
    fn calculate_cost(&self) -> f64;

    // Default Method: ทุก Struct ที่ใช้ Trait นี้จะได้เมธอดแปลงเป็นเงินบาทไปใช้ฟรีๆ!
    fn cost_in_thb(&self, exchange_rate: f64) -> f64 {
        self.calculate_cost() * exchange_rate
    }
}
pub struct AiUsage {
    pub model: AiModel,
    pub input_tokens: u32,
    pub output_tokens: u32,
    pub cached_tokens: u32,
}

impl AiUsage {
    // Associated Function: ตัวช่วยสร้างข้อมูลใหม่ (Constructor)
    pub fn new(model: AiModel, input: u32, output: u32, cached: u32) -> Self {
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

pub struct VectorDbUsage {
    pub index_name: String,
    pub storage_gb: f64,
    pub price_per_gb: f64,
}

impl CostCalculable for VectorDbUsage {
    fn calculate_cost(&self) -> f64 {
        self.storage_gb * self.price_per_gb
    }
}
