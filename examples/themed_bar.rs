use loaders::{ProgressBar, Theme};
use std::thread;
use std::time::Duration;

fn main() {
    for theme in Theme::all() {
        println!("theme: {}", theme.name());
        let pb = ProgressBar::new(100);
        pb.set_style(theme.style());
        pb.set_message(theme.name());
        for _ in 0..100 {
            pb.inc(1);
            thread::sleep(Duration::from_millis(5));
        }
        pb.finish_with_message("done");
    }
}
