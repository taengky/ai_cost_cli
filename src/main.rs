// ฟังก์ชันที่ 1: รับชื่อโมเดล (&str) แล้วคืนค่า Tuple (ราคาปกติ, ราคา Cached) ต่อ 1,000 tokens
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

// ฟังก์ชันที่ 2: คำนวณค่าใช้จ่ายรวมทั้งหมด
fn calculate_total_cost(
    standard_tokens: u32,
    cached_tokens: u32,
    standard_rate: f64,
    cached_rate: f64,
) -> f64 {
    let standard_cost = (standard_tokens as f64 / 1000.0) * standard_rate;
    let cached_cost = (cached_tokens as f64 / 1000.0) * cached_rate;

    standard_cost + cached_cost //return values
}

fn estimate_remainig_requests(budget: f64, cost_per_request: f64) -> u32 {
    (budget / cost_per_request) as u32
}

fn main() {
    // 1. กฎเหล็กข้อที่ 1: ตัวแปรใน Rust แก้ไขค่าไม่ได้ (Immutable) เสมอ
    let model_name = "gemini-2.5-pro";
    // 2. ถ้าอยากแก้ไขค่าได้ ต้องประกาศคำว่า `mut` (Mutable) กำกับไว้ชัดเจน
    let input_tokens: u32 = 1500;
    let out_tokens: u32 = 350;
    let cached_tokens: u32 = 500;

    // แกะค่าออกจาก Tuple (Destructuring)
    let (standard_rate, cached_rate) = get_model_rates(model_name);
    let total_standard = input_tokens + out_tokens;
    let total_cost =
        calculate_total_cost(total_standard, cached_tokens, standard_rate, cached_rate);

    let budget: f64 = 5.0;
    let estimated_standard = estimate_remainig_requests(budget, standard_rate);
    let estimated_cached = estimate_remainig_requests(budget, cached_rate);

    println!("=== AI Usage Report ===");
    println!("Model: {}", model_name);
    println!(
        "Standard Tokens: {} | Cached Tokens: {}",
        total_standard, cached_tokens
    );
    println!("Grand TotalCost: ${:.5}", total_cost); // {:.5} คือแสดงทศนิยม 5 ตำแหน่ง

    println!("Standard Cost Estimated {}:", estimated_standard);
    println!("Cached Cost Estimated {}:", estimated_cached);

    // เงื่อนไข if / else ใน Rust ไม่ต้องใส่วงเล็บ () รอบเงื่อนไข
    if total_cost > 0.01 {
        println!("Alert: High cost request");
    } else {
        println!("Staus: Cost is within normal budget");
    }
}
