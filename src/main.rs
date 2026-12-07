mod models;
mod tracker;
use models::{AiModel, AiUsage, CostCalculable, VectorDbUsage};
use tracker::{UsageTracker, print_receipt, sum_all_costs};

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
