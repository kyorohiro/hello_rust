pub mod files {
    use std::io;
    use std::path::Path;
    use tokio::fs;

    #[derive(Debug)]
    pub struct EntryInfo {
        pub name: String,
        pub is_dir: bool,
        pub is_file: bool,
    }


    pub async fn list(base_dir: &str, path: &str) -> io::Result<Vec<EntryInfo>> {
        println!("> list base_dir:{:?} path:{:?}", base_dir, path);
        let target_dir = Path::new(base_dir).join(path);
        let mut result = Vec::new();

        let mut entries = fs::read_dir(&target_dir).await?;

        while let Some(entry) = entries.next_entry().await? {
            let file_type = entry.file_type().await?;
            let file_name = entry.file_name().to_string_lossy().into_owned();

            result.push(EntryInfo {
                name: file_name,
                is_dir: file_type.is_dir(),
                is_file: file_type.is_file(),
            });
        }

        Ok(result)
    }
}


pub fn greet() {
    println!("hello");
}

pub fn bye() {
    println!("bye");
}