use loaders::{ProgressBar, ProgressStyle};
use std::thread;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let style = ProgressStyle::with_template(
        "{prefix} [{bar:40}] {pos}/{len} | {per_sec:.2}/s | ETA: {eta} | Elapsed: {elapsed}",
    )?;
    let pb = ProgressBar::builder()
        .length(120)
        .style(style)
        .prefix("records")
        .build();

    for i in 0..120 {
        pb.inc(1);
        let delay = if i % 30 < 10 { 12 } else { 35 };
        thread::sleep(Duration::from_millis(delay));
    }
    let rate = pb.per_sec();
    let elapsed = pb.elapsed();
    pb.finish_with_message("complete");
    println!(
        "processed {} records in {:?} ({rate:.2}/s)",
        pb.position(),
        elapsed
    );
    Ok(())
}
