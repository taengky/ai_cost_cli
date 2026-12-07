use crate::models::{AiUsage, CostCalculable};
use std::collections::HashMap;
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
