fn main() {
    // 1. กฎเหล็กข้อที่ 1: ตัวแปรใน Rust แก้ไขค่าไม่ได้ (Immutable) เสมอ
    let model_name = "claude-sonnet-4-6";
    // 2. ถ้าอยากแก้ไขค่าได้ ต้องประกาศคำว่า `mut` (Mutable) กำกับไว้ชัดเจน
    let mut input_tokens: u32 = 1200;
    let out_tokens: u32 = 350;
    let cached_tokens: u32 = 500;

    // สมมติว่ามีข้อความส่งเข้ามาเพิ่ม เลยบวก Token เข้าไป
    input_tokens += 300;

    // 3. ตัวเลขทศนิยมใน Rust นิยมใช้ f64 (64-bit float)
    let cost_per_token: f64 = 0.003;

    // 4. กฎเหล็กข้อที่ 2: Rust ไม่แปลง Type ให้อัตโนมัติ (No Implicit Coercion)
    // จะเอา u32 มาคำนวณร่วมกับ f64 ต้องแปลงเป็น f64 ด้วยคำว่า `as f64` ก่อนเสมอ
    let total_tokens = input_tokens + out_tokens;
    let total_cost = (total_tokens as f64 / 1000.0) * cost_per_token;

    let cached_cost: f64 = (cached_tokens as f64 / 1000.0) * (cost_per_token * 0.5);

    let total: f64 = total_cost + cached_cost;

    // 5. การแสดงผล (สังเกตเครื่องหมาย ! หลัง println แปลว่าเป็น Macro ไม่ใช่ฟังก์ชันปกติ)
    println!("=== AI Usage Report ===");
    println!("Model: {}", model_name);
    println!("Total Tokens: {}", total_tokens);
    println!("Estimated Cost: ${:.5}", total_cost); // {:.5} คือแสดงทศนิยม 5 ตำแหน่ง
    println!("Total Cost: ${:.5}", total);
}
