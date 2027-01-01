---
outline: [2, 3]
---

# LNU Elytra 客户端指南

Flutter 客户端 **v1.0.5**

## 下载与安装 {#下载}

| 点击下载                                                                             |
| ------------------------------------------------------------------------------------ |
| [Android](https://oss.mcitem.net/archive/lnuElytra/v1.0.5/app-arm64-v8a-release.apk) |
| [Windows x64](https://oss.mcitem.net/archive/lnuElytra/v1.0.5/windows-x64.zip)       |
| [Linux x64](https://oss.mcitem.net/archive/lnuElytra/v1.0.5/linux-x64.tar.gz)        |
| [macOS](https://oss.mcitem.net/archive/lnuElytra/v1.0.5/macos.tar.gz)                |
| [iOS （需自签名）](https://oss.mcitem.net/archive/lnuElytra/v1.0.5/ios.ipa)          |
| [GitHub Releases](https://github.com/mcitem/lnu_elytra/releases)                     |

使用方法：

打开压缩包，点「全部解压缩」，再到解压后的文件夹里运行 `lnu_elytra.exe`。

![Windows 资源管理器中的全部解压缩按钮](../assets/unzip.png)

![Android 安装提示与继续安装按钮](../assets/continue.png)

::: details Android 其他架构

| 架构      | 安装包                                                                                     | SHA-1                                                                                        |
| --------- | ------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------- |
| ARM64     | [arm64-v8a](https://oss.mcitem.net/archive/lnuElytra/v1.0.5/app-arm64-v8a-release.apk)     | [校验文件](https://oss.mcitem.net/archive/lnuElytra/v1.0.5/app-arm64-v8a-release.apk.sha1)   |
| ARM 32 位 | [armeabi-v7a](https://oss.mcitem.net/archive/lnuElytra/v1.0.5/app-armeabi-v7a-release.apk) | [校验文件](https://oss.mcitem.net/archive/lnuElytra/v1.0.5/app-armeabi-v7a-release.apk.sha1) |
| x86 64 位 | [x86_64](https://oss.mcitem.net/archive/lnuElytra/v1.0.5/app-x86_64-release.apk)           | [校验文件](https://oss.mcitem.net/archive/lnuElytra/v1.0.5/app-x86_64-release.apk.sha1)      |
| 通用版    | [通用 APK](https://oss.mcitem.net/archive/lnuElytra/v1.0.5/app-release.apk)                | [校验文件](https://oss.mcitem.net/archive/lnuElytra/v1.0.5/app-release.apk.sha1)             |

:::

:::: details Linux 和 macOS 启动命令

在安装包所在目录打开终端，选择对应平台的命令。

::: code-group

```sh [Linux]
tar -xzvf linux-x64.tar.gz
chmod +x ./lnu_elytra
./lnu_elytra
```

```sh [macOS]
tar -xzvf macos.tar.gz
chmod +x ./lnu_elytra.app/Contents/MacOS/lnu_elytra
./lnu_elytra.app/Contents/MacOS/lnu_elytra
```

:::
::::

::: details iOS 自签名安装教程

可参考[使用爱思助手和 Apple ID 为 IPA 安装包签名](https://www.bilibili.com/video/BV1Jg4y1n7hi)。

<iframe
  title="使用 Apple ID 为 IPA 安装包签名"
  src="https://player.bilibili.com/player.html?isOutside=true&aid=822836576&bvid=BV1Jg4y1n7hi&cid=1033272415&p=1"
  loading="lazy"
  allowfullscreen
  style="width:100%; aspect-ratio:16/9; border:0;">
</iframe>
:::

## 登录

尽管支持web登录和csvpn登录，但推荐优先使用普通账密登录方式，否则**登录过期或者账号被踢下线后**能够自动重新登陆

<img src="../assets/login_methods.png" alt="岭南师范学院的四种登录方式" width="400" height="426" />

::: details 其他学校使用

点「自定义地址」，粘贴学校的教务系统登录地址。例如下图中的 `https://jw.gzist.edu.cn/jwglxt/xtgl/login_slogin.html`

![浏览器地址栏里的教务系统登录地址](../assets/login_url_demo.png)
:::

### 网页登录

<img src="../assets/login_web.png" alt="在客户端打开岭南师范学院教务系统登录页" width="2369" height="1310" />

### CSVPN 登录

<img src="../assets/login_csvpn.png" alt="岭南师范学院 WebVPN 认证页和左侧的进入教务按钮" width="2171" height="997" />

### Cookie 登录

::: details 怎么获取 Cookie？

电脑上可以从地址栏左侧的站点信息里查看 Cookie。把名称和值写成 `名称=值`，多项用英文分号分隔，例如 `JSESSIONID=XXX; route=YYY;`。

手机上用 [Via 浏览器](https://viayoo.com/zh-cn/)，点「查看 Cookies」→「复制」。

<img src="../assets/make_cookie_via_0.jpg" alt="Via 浏览器的查看 Cookies 入口" width="400" />
:::

## 选课

请先了解[什么是教学班](./jxb.md)。如下图中，`66172392` 是课程号，`(2026-2027-1)-66172392-01` 为教学班。

<img src="../assets/jxb_demo.png" alt="教务系统中选中的完整教学班号" width="903" height="329" />

## 手动抢课

自行输入教学班搜索和选课

![alt text](../assets/1.png)

## 自动抢课

开始后一直轮询抢课

![alt text](../assets/2.png)

## 编排模式

类似第一第二志愿模式。

比如，首选 `11223344`，备选 `22334455`。把两门课分别加到阶段 1 和阶段 2，点图中两个阶段之间的菜单，选「前面没抢到，再抢」。
只有当抢不到`11223344`时才会开始抢`22334455`

**编排模式建议只使用「前面没抢到，再抢」**

<img src="../assets/grab_plan.png" alt="" width="1303" height="1086" />

## 定时开始

自动抢课和编排模式都支持定时。但是注意，请使用**普通账号密码登录方式**，否则**登录过期或者账号被踢下线后无法正常抢课**

## 常见问题

## 要不要校园网？

如果学校教务系统本身可以公网访问（手机数据流量），则不需要校园网。如果不能公网访问（如岭南师范学院），则必须要连接校内的wifi.

但是可以不付费购买校园网，只连着wifi就行

不买校园网如何抢课:

1.关闭手机数据流量，关闭流量

2.只连接wifi，不需要认证登陆，只连着就行

3.访问教务系统ipv4地址，就能正常登录了。不需要**不需要**不需要**花钱**买校园网

访问地址：

```
http://202.192.143.203
```

<img src="../assets/ipv4.jpg" width=75% />

（在软件中设置自定义端点为这个就行了）

## 注意事项

如果教务系统有更新，抢课软件可能会失效，所以建议使用cookie登录，保证自己还能正常通过网页抢课。
