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

    fn remaining_budget(&self, budget: f64) -> u32 {
        (budget / self.calculate_cost()) as u32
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

fn main() {
    // สังเกตว่าใน main() โค้ดสะอาดและอ่านง่ายขึ้นมาก!
    let mut usage = AiUsage::new(AiModel::Gemini25Pro, 1500, 350, 500);

    let usage2 = AiUsage::new(AiModel::ClaudeSonnet46, 3000, 800, 0);

    // ทดลองเพิ่ม cached tokens ผ่าน Method (&mut self)
    usage.add_cached_tokens(250); // เพิ่มจำนวน cached tokens

    // เรียกพิมพ์รายงานผ่าน Method (&self)
    usage.print_report();

    usage2.print_report();

    let usage3 = AiUsage::new(
        AiModel::Custom {
            name: "llama-3.3-70b".to_string(),
            standard_rate: 0.00059,
            cached_rate: 0.00029,
        },
        2000,
        600,
        400,
    );
    usage3.print_report();

    let budget = usage.remaining_budget(5.0);
    println!("Remaining budget for $5.0: {} usages", budget);
}
