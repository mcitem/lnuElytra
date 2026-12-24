#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = lnu_elytra::Client::new();
    client.login("账号", "密码").await?;
    client.init().await?;

    let course = client.fetch_course("(2025-2026-2)-77101504-02").await?;
    let result = course.try_select_0(&client).await?;
    if result.is_success() {
        println!("选课成功：{}", course.kcmc);
    } else {
        println!("{}", result.msg().unwrap_or("选课失败"));
    }
    Ok(())
}
