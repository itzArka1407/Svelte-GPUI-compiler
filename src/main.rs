use std::{env, num::NonZeroUsize, sync::Arc};
mod evaluate_svelte_code;

const ALLOWED_EXTENSIONS: [&str; 5] = ["ts", "svelte", "js", "html", "css"];

fn main() {
    dotenvy::dotenv().ok();
    let search_dir = env::var("SEARCH_DIR").unwrap();

    let files = Arc::new(get_files(&search_dir));
    // let files = get_files(&search_dir);
    println!("{}", files.len());

    let files_count = files.len();

    let cores = std::thread::available_parallelism()
        .map(NonZeroUsize::get)
        .unwrap_or(0);

    // Actual parallel workers' count, the number of files to be handled by all [0..n) cores
    // and the no. of files to be handled by the last core
    let (parallel_cores, files_per_core, mut extra_files_count) = match files_count {
        n if n < cores => (n, 1, 0),
        n => {
            let files_per_core = n / cores;
            let extra_files_count = n % cores;
            (cores, files_per_core, extra_files_count)
        }
    };

    // The currently evaluated file indices
    let mut file_idx_st; // The starting index of file to be evaluated in the current thread
    let mut file_idx_end = 0; // The end index of the file to be evaluated in the current thread

    let mut handles: Vec<_> = Vec::with_capacity(parallel_cores);

    for i in 0..parallel_cores {
        // Decreasing the extra files' count if present - and adding it onto the thread
        let ex = if extra_files_count == 0 {
            0
        } else {
            extra_files_count -= 1;
            1
        };
        let files_count_for_current_thread = files_per_core + ex;
        file_idx_st = file_idx_end;
        file_idx_end += files_count_for_current_thread;
        let files = files.clone();

        handles.push(std::thread::spawn(move || {
            let f = &files[file_idx_st..file_idx_end];
            println!(
                "THREAD {i} handling on files_count: {}, indices: [{}, {})\n{f:#?}",
                files_count_for_current_thread, file_idx_st, file_idx_end,
            );
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    // let rt = tokio::runtime::Builder::new_multi_thread()
    //     .worker_threads(parallel_cores)
    //     .enable_all()
    //     .build()
    //     .unwrap();
    //
    // rt.block_on(async {})
}

/// Get the files' names for conversion
fn get_files(path: &str) -> Vec<String> {
    ignore::Walk::new(shellexpand::tilde(path).as_ref())
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| {
            e.file_type().is_some_and(|f| {
                e.path()
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| ALLOWED_EXTENSIONS.contains(&e))
                    && f.is_file()
            })
        })
        .map(|e| e.path().to_string_lossy().into_owned())
        .collect()
}
