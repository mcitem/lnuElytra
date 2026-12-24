# Python

[pypi.org/lnu_elytra](https://pypi.org/project/lnu_elytra)

## 安装

```sh
pip install lnu_elytra
```

## 同步客户端

```py
from lnu_elytra import Client

client = Client()
client.login("账号", "密码")
client.init()
course = client.fetch_course("(2025-2026-2)-77101504-02")
result = course.try_select_0(client)
if result.is_success():
    print("选课成功", course.kcmc)
else:
    print("选课失败", result.flag, result.msg)
```

## 异步客户端

```py
import asyncio
from lnu_elytra import AsyncClient


async def main():
    client = AsyncClient()
    await client.login("账号", "密码")
    await client.init()
    course = await client.fetch_course("77101504")
    matches = [jxb for jxb in course.jxb if "星期四第9-10节" in jxb.sksj]
    if len(matches) != 1:
        print(course.kcmc, "匹配到的教学班数量", len(matches))
        return

    result = await client.select_course_jk(course, matches[0].do_id)
    if result.is_success():
        print("选课成功", course.kcmc)
    else:
        print("选课失败", result.flag, result.msg)


asyncio.run(main())
```

## 带日志的完整示例

### 同步

<<< @/../examples/python.py

效果

```
PS E:\> python .\main.py
请输入用户名：1
请输入密码：1
请输入教学班（多个用逗号分割）：1
  2026-05-25T17:56:06.681647Z  INFO lnu_elytra::method::login: 正在登录...
    at src\method\login.rs:17

  2026-05-25T17:56:07.493952Z ERROR lnu_elytra::method::login: 登录失败，未找到用户名
    at src\method\login.rs:71

登陆失败，请检查用户名或者密码是否正确：LoginFailed
```

### 异步

<<< @/../examples/python_async.py
