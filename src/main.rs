use double_think::utils::{run_file, repl};
use ustr::{Ustr, string_cache_iter};
use std::env;

fn main() {
    let args : Vec<String> = env::args().collect();

    if args.len() == 1 {
        println!("Running repl");
        repl();
    } else if args.len() == 2 {
        let path = &args[1];
        run_file(path.into());

        // println!("Cache entries: {} Using {} bytes", ustr::num_entries(), ustr::total_allocated());
        // for (index, str) in string_cache_iter().enumerate() {
        //     println!("{} {}", index, str);
        // }
    } else {
        println!("Usage: double_think [path]");
    }
}
