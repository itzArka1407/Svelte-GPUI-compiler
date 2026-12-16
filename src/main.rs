use std::{env, num::NonZeroUsize};

const ALLOWED_EXTENSIONS: [&str; 5] = ["ts", "svelte", "js", "html", "css"];

fn main() {
    dotenvy::dotenv().ok();
    let search_dir = env::var("SEARCH_DIR").unwrap();

    let files = get_files(&search_dir);
    println!("{files:#?}, {}", files.len());

    let cores = std::thread::available_parallelism()
        .map(NonZeroUsize::get)
        .unwrap_or(0);

    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(cores)
        .enable_all()
        .build()
        .unwrap();

    rt.block_on(async {})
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
