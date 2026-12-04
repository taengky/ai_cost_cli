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

// ฟังก์ชันที่ 1: "ขอยืมไปอ่านเฉยๆ" ด้วย &String (Read-only Borrow)
fn count_estimated_tokens(prompt: &str) -> u32 {
    (prompt.len() as u32) / 4
}

// ฟังก์ชันที่ 2: "ขอยืมไปแก้ไขข้อมูล" ด้วย &mut String (Mutable Borrow)
fn append_system_instruction(prompt: &mut String) {
    prompt.push_str("\n[System: Answer concisely in Thai.]");
}

fn format_ai_log(model: &str, prompt: &str, cost: f64) -> String {
    format!(
        "[LOG] Model: {}\nPrompt Length: {}\nEstimated Cost: ${:.4}",
        model,
        prompt.len(),
        cost
    )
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

    // 1. สร้าง String ที่แก้ไขได้ (user_prompt เป็นเจ้าของข้อมูลนี้)
    let mut user_prompt =
        String::from("Explain how Rust ownership prevents memory leaks in AI pipelines.");

    // 2. ส่งให้ฟังก์ชันที่ 1 "ยืมไปอ่าน" (&user_prompt)
    let tokens_before = count_estimated_tokens(&user_prompt);
    println!("Original prompt: {}", user_prompt);
    println!("Tokens before instructionns: {}", tokens_before);

    // 3. ส่งให้ฟังก์ชันที่ 2 "ยืมไปเติมข้อความ" (&mut user_prompt)
    append_system_instruction(&mut user_prompt);

    // 4. เรายังเป็นเจ้าของ user_prompt อยู่ จึงเรียกใช้ต่อได้สบาย!
    let tokens_after = count_estimated_tokens(&user_prompt);
    println!("\nUpdated Prompth: \n{}", user_prompt);
    println!("Tokens after instructions: {}", tokens_after);

    let log_messaage = format_ai_log(model_name, &user_prompt, total_cost);
    println!("{}", log_messaage);
}
