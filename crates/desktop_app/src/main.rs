//! Desktop application — orchestration binary.

#![forbid(unsafe_code)]

mod composite_loader;
mod repo_sink;

// fn main() {
//     let args: Vec<String> = std::env::args().collect();
//     if args.iter().any(|a| a == "--gui") {
//         if let Err(e) = app_gui::run() {
//             eprintln!("GUI error: {}", e);
//             std::process::exit(1);
//         }
//         return;
//     }
//     // CLI mode: print usage.
//     println!("excel-engine v{}", env!("CARGO_PKG_VERSION"));
//     println!("Usage:");
//     println!("  excel-engine --gui");
//     println!("  excel-engine --file <input.xlsx> --out <output.xlsx>");
//     let file = args
//         .iter()
//         .position(|a| a == "--file")
//         .and_then(|i| args.get(i + 1));
//     let out = args
//         .iter()
//         .position(|a| a == "--out")
//         .and_then(|i| args.get(i + 1));
//     let (Some(file), Some(out)) = (file, out) else {
//         return;
//     };
//     let input = PathBuf::from(file);
//     let output = PathBuf::from(out);
//     let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
//     rt.block_on(async {
//         match workflow::run_default(&input, &output).await {
//             Ok(r) => {
//                 println!("completion: {:?}", r.completion);
//                 println!("rows: {}", r.rows_out);
//                 println!("output: {}", output.display());
//             }
//             Err(e) => {
//                 eprintln!("error: {}", e);
//                 std::process::exit(1);
//             }
//         }
//     });
// }

fn main() {
    if let Err(e) = app_gui::run() {
        eprintln!("GUI error: {}", e);
        std::process::exit(1);
    }
}
