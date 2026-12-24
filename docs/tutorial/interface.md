# API 参考

## 选课流程

1. 登录后调用 `init()`，读取当前选课轮次的参数。
2. 查询并核对课程标题，再从 `course.jxb` 选择教学班。
3. 调用 [`select_course_jk`](#jk) 提交。用 `result.is_success()` 判断结果。

## `Client` 方法

### `new()`

::: code-group

```rs [Rust blocking]
use lnu_elytra::blocking::Client;
let mut client = Client::new();
// 自定义教务系统地址
let mut client = Client::new_with_base("http://jwxt.gcc.edu.cn")?;
```

```rs [Rust async]
use lnu_elytra::Client;
let mut client = Client::new();
let mut client = Client::new_with_base("http://jwxt.gcc.edu.cn".parse()?);
```

```py [Python]
client = Client()
client = Client(base="http://jwxt.gcc.edu.cn")
```

:::

### `login(username, password)`

- 用途：执行登录流程
- 参数：
  - `username`: 学号
  - `password`: 密码
- 返回：`String` — 登录用户的 `sessionUserKey`

::: code-group

```rs [Rust]
let session_user_key = client.login("账号", "密码")?;
```

```py [Python]
session_user_key = client.login("账号", "密码")
```

:::

### `check_login()`

- 用途：检查当前会话是否已登录
- 返回：`String` — 登录用户的 `sessionUserKey`

::: code-group

```rs [Rust]
let session_user_key = client.check_login()?;
```

```py [Python]
session_user_key = client.check_login()
```

:::

### `jziotlogin()`

- 用途：通过 SSO 单点登录（jziotlogin）完成登录
- 返回：`String` — 登录用户的 `sessionUserKey`
- 仅在 Rust async `Client` 中可用
- 仅限用于csvpn自动授权登录

::: code-group

```rs [Rust]
let session_user_key = client.jziotlogin().await?;
```

:::

### `init()`

- 用途：初始化选课上下文，供后续查询/选课使用

每次使用仅需调用一次，可供同时选多个课程使用

::: warning
如果选课尚未开始，调用会出现`NotyetStarted`错误，需要妥善处理
:::

::: code-group

```rs [Rust]
client.init()?;
```

```py [Python]
client.init()
```

:::

### `fetch_course(q)`

按[完整教学班名称或课程号](./jxb.md)查询。同步和异步客户端都只返回匹配到的第一门 `Course`，其教学班列表位于 `course.jxb`。

::: code-group

```rs [Rust blocking]
let course = client.fetch_course("(2025-2026-2)-77101504-02")?;
```

```rs [Rust async]
let course = client.fetch_course("(2025-2026-2)-77101504-02").await?;
```

```py [Python Client]
course = client.fetch_course("(2025-2026-2)-77101504-02")
```

```py [Python AsyncClient]
course = await client.fetch_course("(2025-2026-2)-77101504-02")
```

:::

### `select_course_jk(course, course_do_id)` {#jk}

新版接口 `zzxkyzbjk_xkBcZyZzxkYzb` 参数使用查询返回的完整 `Course` 对象和目标教学班的 `do_id`。

::: code-group

```rs [Rust blocking]
let result = client.select_course_jk(&course, &course.jxb[0].do_id)?;
```

```rs [Rust async / Flutter FClient]
let result = client.select_course_jk(&course, &course.jxb[0].do_id).await?;
```

```py [Python Client]
result = client.select_course_jk(course, course.jxb[0].do_id)
```

```py [Python AsyncClient]
result = await client.select_course_jk(course, course.jxb[0].do_id)
```

:::

### `select_course(course_id, course_do_id)`

- 旧版选课接口，不建议继续使用
- 参数来源：
  - `course_id`: 来自 `Course.kch_id`
  - `course_do_id`: 来自选定 `Jxb.do_id`

::: code-group

```rs [Rust]
client.select_course(&course.kch_id, &course.jxb[0].do_id)?;
```

```py [Python]
client.select_course(course.kch_id, course.jxb[0].do_id)
```

:::

### `ver()`

- 用途：获取教务系统前端版本号
- 返回：`Option<String>` — 版本号，未获取到时为 `None`

::: code-group

```rs [Rust]
let ver = client.ver()?;
```

```py [Python]
ver = client.ver()
```

:::

### `insert_cookie(cookie)`

- 用途：向会话中插入**单条** Cookie，便于调试或接管会话
- 参数：
  - `cookie`: Cookie 字符串，整体作为一条 `Set-Cookie` 解析；分号后的内容被视为 Cookie 属性（如 `Path`、`HttpOnly`），而非独立的 Cookie
- Feature：仅在启用 `reqwest_cookie_store` 时可用

::: code-group

```rs [Rust]
client.insert_cookie("JSESSIONID=xxxx")?;
client.insert_cookie("zstack_cookie=YYY")?;
```

```py [Python]
client.insert_cookie("JSESSIONID=xxxx")
client.insert_cookie("zstack_cookie=YYY")
```

:::

### `insert_cookies(cookies)`

- 用途：一次性插入**多条** Cookie，便于调试或接管会话
- 参数：
  - `cookies`: 以 `;` 分隔的多条 Cookie 字符串，每段作为独立 Cookie 分别插入
- Feature：仅在启用 `reqwest_cookie_store` 时可用

::: tip insert_cookie vs insert_cookies

- `insert_cookie` 将整个字符串按 `Set-Cookie` 头格式解析，只有第一个 `name=value` 对会被写入，分号之后的部分被当作 Cookie 属性（`Path`、`Domain`、`HttpOnly` 等）忽略。适合插入单条 Cookie 或带属性的完整 `Set-Cookie` 值。
- `insert_cookies` 先按 `;` 拆分字符串，再逐段调用 `insert_cookie`。适合一次性写入多条 Cookie，例如浏览器 `document.cookie` 或请求头 `Cookie` 的格式：`name1=value1; name2=value2`。
  :::

::: code-group

```rs [Rust]
client.insert_cookies("JSESSIONID=xxxx; X-LB=yyyy")?;
client.insert_cookies("JSESSIONID=xxxx; zstack_cookie=YYY")?;
```

```py [Python]
client.insert_cookies("JSESSIONID=xxxx; X-LB=yyyy")
client.insert_cookies("JSESSIONID=xxxx; zstack_cookie=YYY")
```

:::

### `clear_cookie()`

- 用途：清除所有 Cookie，恢复默认会话行为
- Feature：仅在启用 `reqwest_cookie_store` 时可用

::: code-group

```rs [Rust]
client.clear_cookie();
```

```py [Python]
client.clear_cookie()
```

:::

### `cookies()`

- 用途：获取当前会话中的关键 Cookie 字符串
- 返回：`Option<String>` — Cookie 字符串，无 Cookie 时为 `None`
- Feature：仅在启用 `reqwest_cookie_store` 时可用
- 仅在 Rust async `Client` 中可用

::: code-group

```rs [Rust]
let cookies: Option<String> = client.cookies();
```

:::

### `set_converter(converter)`

- 用途：设置 URL 转换器，用于 WebVPN 等场景
- Feature：仅在启用 `converter` 时可用

::: code-group

```rs [Rust]
use lnu_elytra::{Client, csvpn_converter};
let client = Client::new().set_converter(csvpn_converter);
```

:::

## `Course` 方法 {#course-methods}

这些方法会直接提交选课。若没有匹配的教学班，Rust 返回 `JxbNotFound`，Python 抛出异常，不发送选课请求。

### `try_select_0(client)`

使用当前课程和第一个教学班的 `do_id` 调用 `select_course_jk`。

::: code-group

```rs [Rust async]
let result = course.try_select_0(&client).await?;
```

```rs [Rust blocking]
let result = course.try_select_0_blocking(&client)?;
```

```py [Python Client]
result = course.try_select_0(client)
```

```py [Python AsyncClient]
result = await course.async_try_select_0(client)
```

:::

### `try_select_by_time(client, q)`

使用当前课程和第一个 `sksj` 包含 `q` 的教学班的 `do_id` 调用 `select_course_jk`。

::: code-group

```rs [Rust async]
let result = course.try_select_by_time(&client, "星期四第9-10节").await?;
```

```rs [Rust blocking]
let result = course.try_select_by_time_blocking(&client, "星期四第9-10节")?;
```

```py [Python Client]
result = course.try_select_by_time(client, "星期四第9-10节")
```

```py [Python AsyncClient]
result = await course.async_try_select_by_time(client, "星期四第9-10节")
```

:::

## Flutter

启用 `__flutter`

```yml
# flutter_rust_bridge.yaml
rust_input: crate::api,lnu-elytra::flutter
rust_root: rust/
dart_output: lib/src/rust
```
