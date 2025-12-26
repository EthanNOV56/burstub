use burstub::{
    common::burstub_instance::{BurstUBBuilder, FortTableWriter, ResultWriter},
    concurrency::transaction::TransactionState,
};

use anyhow::Result;
use rand::random_bool;

const UB: &str = "☢️> ";
const UB_WAIT: &str = "☣️☣️☣️ ";
const FERRIS: &str = "🦀> ";
const UB_RATIO: f64 = 0.1145141919810;

fn main() -> Result<()> {
    let mut disable_tty = true;

    let config = rustyline::Config::builder()
        .max_history_size(1024)?
        // .multi_line(true)?
        .build();

    let mut rl: rustyline::Editor<(), _> = rustyline::Editor::with_config(config)?;

    let mut burstub = BurstUBBuilder::new().set_path("test.burstub").build();

    // burstub.generate_mock_table();
    // burstub.generate_test_table();
    // burstub.enable_managed_txn();

    println!("Welcome to the BurstUB shell! Type \\help to learn more.");
    println!("[FBI WARNING] Miri UNPASSED!\n");

    loop {
        let mut query = String::new();
        let mut first_line = true;
        loop {
            let mut context_prompt = if random_bool(UB_RATIO) {
                UB.to_string()
            } else {
                FERRIS.to_string()
            };
            if let Some(txn) = burstub.current_managed_txn() {
                context_prompt = match txn.get_transaction_state() {
                    TransactionState::Running => {
                        format!("txn{}> ", txn.get_transaction_id_human_readable())
                    }
                    _ => format!(
                        "txn{} ({})> ",
                        txn.get_transaction_id_human_readable(),
                        txn.get_transaction_state()
                    ),
                };
            }
            let line_prompt = if first_line {
                &context_prompt
            } else {
                if random_bool(UB_RATIO) {
                    UB_WAIT
                } else {
                    "... "
                }
            };
            if disable_tty {
                if let Ok(query_line) = rl.readline(line_prompt) {
                    query.push_str(&query_line);
                } else {
                    return Ok(());
                }
                if query.ends_with(";") || query.starts_with("\\") {
                    break;
                }
                query.push_str("\n");
            } else {
                //       char *query_c_str = linenoise(line_prompt.c_str());
                //       if (query_c_str == nullptr) {
                //         return 0;
                //       }
                //       query += query_c_str;
                //       linenoiseFree(query_c_str);
                if query.ends_with(";") || query.starts_with("\\") {
                    break;
                }
                query.push_str("\n");
            }
            first_line = false;
        }

        //   if (!disable_tty) {
        //     linenoiseHistoryAdd(query.c_str());
        //   }

        let writer = FortTableWriter::new();
        if let Err(err) = burstub.execute_sql(&query, &writer, None) {
            eprintln!("Error executing SQL query: {}", err);
        } else {
            writer.write_result();
        }
    }
}
