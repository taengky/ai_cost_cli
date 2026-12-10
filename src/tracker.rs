use crate::models::{AiModel, AiUsage, CostCalculable};
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
pub struct UsageTracker {
    records: Vec<AiUsage>,
}

impl UsageTracker {
    pub fn new() -> Self {
        Self {
            records: Vec::new(),
        }
    }

    pub fn add_record(&mut self, usage: AiUsage) {
        self.records.push(usage);
    }

    pub fn grand_total_cost(&self) -> f64 {
        let mut total = 0.0;
        for item in &self.records {
            total += item.calculate_cost();
        }
        total
    }

    pub fn print_summary_by_model(&self) {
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

    pub fn most_expensive_request(&self) -> Option<&AiUsage> {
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

    pub fn load_from_file(&mut self, filesname: &str) {
        // 1. อ่านไฟล์ทั้งหมด (ถ้ายังไม่มีไฟล์ ก็แค่ข้ามไป ไม่ต้อง Error)
        if let Ok(content) = fs::read_to_string(filesname) {
            // 2. วนลูปทีละบรรทัดจาก content
            for line in content.lines() {
                // 3. หั่นข้อความแต่ละบรรทัดด้วยลูกน้ำ ',' แล้วเก็บลง Vec<&str>
                let parts: Vec<&str> = line.split(',').collect();
                // 4. เช็กว่ามีครบ 4 ช่องไหม (model, input, output, cached)
                if parts.len() == 4 {
                    if let (Ok(models), Ok(input), Ok(output), Ok(cached)) = (
                        AiModel::from_name(&parts[0]),
                        parts[1].trim().parse::<u32>(),
                        parts[2].trim().parse::<u32>(),
                        parts[3].trim().parse::<u32>(),
                    ) {
                        let usage = AiUsage::new(models, input, output, cached);
                        self.add_record(usage);
                    }
                }
            }
        }
    }

    pub fn append_to_file(&self, filesname: &str, usage: &AiUsage) -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(filesname)?;
        writeln!(
            file,
            "{}, {}, {}, {}",
            usage.model, usage.input_tokens, usage.output_tokens, usage.cached_tokens
        )?;
        Ok(())
    }
}
pub fn print_receipt(label: &str, item: &impl CostCalculable) {
    println!(
        "Receipt - {} ${:.5} | ฿{:.2}",
        label,
        item.calculate_cost(),
        item.cost_in_thb(34.5)
    );
}

pub fn sum_all_costs<T: CostCalculable>(items: &[T]) -> f64 {
    let mut total = 0.0;
    for item in items {
        total += item.calculate_cost();
    }
    total
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::models::{AiModel, AiUsage};

    #[test]

    fn test_tracker_summary_and_most_expensive() {
        let mut tracker = UsageTracker::new();
        let cheap_usage = AiUsage::new(AiModel::Gpt40Mini, 1000, 1000, 0);
        let expensive_usage = AiUsage::new(AiModel::ClaudeSonnet46, 5000, 2000, 0);

        tracker.add_record(cheap_usage);
        tracker.add_record(expensive_usage);

        assert!(tracker.grand_total_cost() > 0.0);

        if let Some(top) = tracker.most_expensive_request() {
            assert_eq!(top.model, AiModel::ClaudeSonnet46)
        } else {
            panic!("Expected a record in tracker, got None")
        }
    }
}
