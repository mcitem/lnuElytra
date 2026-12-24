fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = lnu_elytra::blocking::Client::new();
    client.login("账号", "密码")?;
    client.init()?;
    let course = client.fetch_course("(2025-2026-2)-77101504-02")?;
    let result = course.try_select_0_blocking(&client)?;
    if result.is_success() {
        println!("选课成功：{}", course.kcmc);
    } else {
        eprintln!("{}", result.msg().unwrap_or("选课失败"));
    }
    Ok(())
}
