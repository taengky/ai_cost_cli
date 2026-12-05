fn get_model_rates(model_name: &str) -> (f64, f64) {
    match model_name {
        "claude-sonnet-4-6" => (0.003, 0.0015),
        "gpt-40" => (0.0025, 0.00125),
        "gpt-40-mini" => (0.000125, 0.0000745),
        "gemini-2.5-pro" => (0.00125, 0.0003125),
        _ => {
            //_ use for other conditiions
            println!(
                "Warning: Unknow model '{}', using default rate.",
                model_name
            );
            (0.01, 0.0005)
        }
    }
}
// 1. สร้างพิมพ์เขียวข้อมูลสำหรับการใช้งาน AI 1 ครั้ง
struct AiUsage {
    model_name: String,
    input_tokens: u32,
    output_tokens: u32,
    cached_tokens: u32,
}

impl AiUsage {
    // Associated Function: ตัวช่วยสร้างข้อมูลใหม่ (Constructor)
    fn new(model: &str, input: u32, output: u32, cached: u32) -> Self {
        Self {
            model_name: model.to_string(),
            input_tokens: input,
            output_tokens: output,
            cached_tokens: cached,
        }
    }

    // Method (&self): ขอยืมข้อมูลตัวเองไปคำนวณราคารวม
    fn calculate_cost(&self) -> f64 {
        let (standard_rate, cached_rate) = get_model_rates(&self.model_name);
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
        println!("Model: {}", self.model_name);
        println!(
            "Token -> Input: {} | Output: {} | Cached: {}",
            self.input_tokens, self.output_tokens, self.cached_tokens
        );
        println!("Total Cost: ${:.5}", self.calculate_cost());
    }
}

fn main() {
    // สังเกตว่าใน main() โค้ดสะอาดและอ่านง่ายขึ้นมาก!
    let mut usage = AiUsage::new("gemini-2.5-pro", 1500, 350, 500);

    let usage2 = AiUsage::new("claude-sonnet-4-6", 3000, 800, 0);

    // ทดลองเพิ่ม cached tokens ผ่าน Method (&mut self)
    usage.add_cached_tokens(250); // เพิ่มจำนวน cached tokens
    let budget = usage.remaining_budget(5.0);
    // เรียกพิมพ์รายงานผ่าน Method (&self)
    usage.print_report();
    println!("Remaining budget for $5.0: {} usages", budget);
    usage2.print_report();
}
