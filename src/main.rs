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

    // คืนชื่อโมเดลสำหรับแสดงผลในรายงาน
    fn display_name(&self) -> &str {
        match self {
            AiModel::ClaudeSonnet46 => "claude-sonnet-4-6",
            AiModel::Gpt40 => "gpt-4.0",
            AiModel::Gpt40Mini => "gpt-4.0-mini",
            AiModel::Gemini25Pro => "gemini-2.5-pro",
            AiModel::DeepSeekR1 => "deepseek-r1",
            AiModel::Custom { name, .. } => name, // Deref Coercion แปลง &String เป็น &str ให้อัตโนมัติ
        }
    }
}

//สร้างพิมพ์เขียวข้อมูลสำหรับการใช้งาน AI 1 ครั้ง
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

    // Method (&self): ขอยืมข้อมูลตัวเองไปคำนวณราคารวม
    fn calculate_cost(&self) -> f64 {
        let (standard_rate, cached_rate) = self.model.rates();
        let standard_tokens = self.input_tokens + self.output_tokens;

        let standard_cost = (standard_tokens as f64 / 1000.0) * standard_rate;
        let cached_cost = (self.cached_tokens as f64 / 1000.0) * cached_rate;
        standard_cost + cached_cost
    }

    fn add_cached_tokens(&mut self, extra_tokens: u32) {
        self.cached_tokens += extra_tokens;
    }
    // 2. อัปเกรดให้คืนค่า Option<u32> เพื่อป้องกันหารศูนย์อย่างปลอดภัย
    fn remaining_budget(&self, budget: f64) -> Option<u32> {
        let cost = self.calculate_cost();
        if cost == 0.0 {
            None
        } else {
            Some((budget / cost) as u32)
        }
    }

    // Method (&self): พิมพ์รายงานสรุปผล
    fn print_report(&self) {
        println!("=== AI Usage Report ===");
        println!("Model: {}", self.model.display_name());
        println!(
            "Token -> Input: {} | Output: {} | Cached: {}",
            self.input_tokens, self.output_tokens, self.cached_tokens
        );
        println!("Total Cost: ${:.5}", self.calculate_cost());
    }
}

fn process_request(model_input: &str, input: u32, output: u32) -> Result<f64, String> {
    let model = AiModel::from_name(model_input)?;
    let usage = AiUsage::new(model, input, output, 0);
    Ok(usage.calculate_cost())
}

fn main() {
    // จำลองชื่อโมเดลที่รับเข้ามา (มีทั้งตัวพิมพ์ใหญ่ปน และชื่อโมเดลที่ไม่มีอยู่จริง)
    let raw_input = [" Gemini-2.5-Pro ", "gpt-40", "deepseek-r1", "gpt-99-turbo"];

    for raw_name in raw_input {
        // ใช้ match จัดการ Result<AiModel, String>
        match AiModel::from_name(raw_name) {
            Ok(model) => {
                let mut usage = AiUsage::new(model, 1500, 350, 500);
                usage.add_cached_tokens(250);
                usage.print_report();

                // ใช้ match จัดการ Option<u32>
                match usage.remaining_budget(5.0) {
                    Some(count) => println!("Remaining budget for $5.0: {} usage\n", count),
                    None => println!("Remaining budge: Unlimited( Zero cost request\n"),
                }
            }
            Err(err_msg) => {
                println!("Error: {}\n", err_msg);
            }
        }
    }

    let custom_model = AiModel::Custom {
        name: "Local Ollama".to_string(),
        standard_rate: 0.0,
        cached_rate: 0.0,
    };

    let usage_custom = AiUsage::new(custom_model, 1500, 350, 500);
    let _remaining_budget = usage_custom.remaining_budget(5.0);

    println!("{:?}", _remaining_budget);

    println!("Quick cost: {:?}", process_request("GPT-4o", 1000, 500));
}
