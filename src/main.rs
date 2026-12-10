mod models;
mod tracker;
use models::{AiModel, AiUsage, CostCalculable, VectorDbUsage};
use std::env;
use tracker::{UsageTracker, print_receipt, sum_all_costs};

fn main() {
    let args: Vec<String> = env::args().collect();

    let mut tracker = UsageTracker::new();
    tracker.load_from_file("usage_log.txt");

    if args.len() < 5 {
        println!("Usage: cargo run -- <model> <input_tokens> <out_tokens> <cached_tokens>");
        println!("Example: cargo run -- gemini-2.5-pro 1500 350 500");
        return;
    }

    if let (Ok(model), Ok(input), Ok(output), Ok(cached)) = (
        AiModel::from_name(&args[1]),
        args[2].parse::<u32>(),
        args[3].parse::<u32>(),
        args[4].parse::<u32>(),
    ) {
        let new_usage = AiUsage::new(model, input, output, cached);
        if let Err(e) = tracker.append_to_file("usage_log.txt", &new_usage) {
            eprintln!("Save error: {}", e);
        }
        tracker.add_record(new_usage);
        tracker.print_summary_by_model();
    } else {
        println!("Error: Invalid model name or token numbers");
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

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test_gemini_cost_acalculation() {
        let usage = AiUsage::new(AiModel::Gemini25Pro, 1000, 1000, 0);
        let cost = usage.calculate_cost();
        assert!((cost - 0.0025).abs() < 1e-6);
    }

    #[test]
    fn test_parse_model_name() {
        let valid_input = "claude-sonnet-4-6";
        let invalid_input = "unknown-gpt-99";

        let res_ok = AiModel::from_name(valid_input);
        let res_err = AiModel::from_name(invalid_input);

        assert_eq!(res_ok, Ok(AiModel::ClaudeSonnet46));
        assert!(res_err.is_err());
    }

    #[test]
    fn test_vector_db_cost() {
        let db_usage = VectorDbUsage {
            index_name: "docs".to_string(),
            storage_gb: 10.0,
            price_per_gb: 0.25,
        };

        let cost = db_usage.calculate_cost();

        assert!((cost - 2.5).abs() < 1e-6)
    }
}
