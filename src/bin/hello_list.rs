
#[tokio::main]
async fn main() {
    println!("> main");
    let c = file_server::app_utils::files::list("./", "").await;
    let r = c.ok();
    if let Some(v) = r {
        println!("has value");
        println!("{}", v.len());
        for i in 0..v.len() {
            if let Some(v) = v.get(i) {
                println!("{} {:?} {} ", i, v, v.name);
            }
        }
    }
}
