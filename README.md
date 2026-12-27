<div align="center">

  <img src="build/icon-256.png" alt="一二布布桌宠" width="96" height="96" />
  <h1>一二布布桌宠 · YIERBUBU Desktop</h1>
  <p>
    <strong>纯 Rust 原生 · 超低内存的「一二和布布」GIF 桌面宠物</strong><br />
    <sub>Win32 分层窗口 · 单 exe 约 0.4 MB · 100+ 张精选表情包 · 拖拽抛投 · 打字 / 鼠标互动 · 右键分类点播 · 托盘与窗口体验</sub>
  </p>
  <p>
    <a href="Cargo.toml"><img src="https://img.shields.io/badge/Version-v0.3.0-f28ba6?style=flat-square" alt="Version v0.3.0" /></a>
    <a href="Cargo.toml"><img src="https://img.shields.io/badge/Rust-Native%20Win32-c98660?style=flat-square&logo=rust&logoColor=fff" alt="Rust Native Win32" /></a>
    <a href="#quickstart"><img src="https://img.shields.io/badge/Platform-Windows%2010%2F11-818cf8?style=flat-square&logo=windows&logoColor=fff" alt="Windows 10/11" /></a>
    <a href="docs/开发与打包.md"><img src="https://img.shields.io/badge/Memory-~10--25%20MB-22c55e?style=flat-square" alt="Low memory" /></a>
    <a href="asset/meme-picked"><img src="https://img.shields.io/badge/Memes-100%2B%20GIFs%20%2F%2017.2%20MB-f28ba6?style=flat-square" alt="100+ GIFs / 17.2 MB" /></a>
  </p>
  <p>
    <a href="#demos"><strong>🎬 实机演示</strong></a> &nbsp;·&nbsp;
    <a href="#features"><strong>✨ 核心特性</strong></a> &nbsp;·&nbsp;
    <a href="#interactions"><strong>🎮 交互与待机</strong></a> &nbsp;·&nbsp;
    <a href="#settings"><strong>⚙️ 右键菜单与托盘</strong></a> &nbsp;·&nbsp;
    <a href="#memes"><strong>🧩 素材与全量包</strong></a> &nbsp;·&nbsp;
    <a href="#quickstart"><strong>🛠️ 运行与构建</strong></a>
  </p>
</div>
<br />

<a id="demos"></a>
## 实机演示

<table>
  <tr>
    <td align="center" width="50%" valign="top">
      <img src="docs/images/cover.png" alt="一二卖萌封面" width="360" />
      <br />
      <strong>🐼 一二 · 卖萌营业中</strong>
      <br />
      <sub>应用图标与封面均取自「一二_卖萌2」</sub>
    </td>
    <td align="center" width="50%" valign="top">
      <img src="asset/meme-picked/一二布布_贴贴9.gif" alt="一二布布贴贴" width="220" />
      <br />
      <strong>💕 一二布布 · 贴贴</strong>
      <br />
      <sub>双人专属贴纸，切换「一二布布」角色或点播「双人互动」即可看到</sub>
    </td>
  </tr>
</table>

<a id="features"></a>
## 核心特性与动态彩蛋

<table>
  <tr>
    <td align="center" width="50%" valign="top">
      <img src="asset/meme-picked/布布_吃汉堡.gif" alt="布布吃汉堡" width="180" />
      <br />
      <strong>🍔 吃点啥 · 右键投喂</strong>
      <br />
      <sub>吃汉堡、吃薯条、吃西瓜、吃泡面、吃鸡、再来一点……点播即播</sub>
    </td>
    <td align="center" width="50%" valign="top">
      <img src="asset/meme-picked/一二_用电脑5.gif" alt="一二用电脑" width="180" />
      <br />
      <strong>💻 上班 / 学习 · 自动摸鱼</strong>
      <br />
      <sub>闲置时在「用电脑、思考、拖地、上班」等动作之间随机切换</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%" valign="top">
      <img src="asset/meme-picked/一二_骑滑板车5.gif" alt="一二骑滑板车" width="180" />
      <br />
      <strong>🛴 出去玩 · 会走会跑会抛投</strong>
      <br />
      <sub>可移动贴纸会在屏幕工作区里自动溜达；左键按住拖动、甩出还能弹跳落地</sub>
    </td>
    <td align="center" width="50%" valign="top">
      <img src="asset/meme-picked/一二布布_靠肩睡.gif" alt="一二布布靠肩睡" width="220" />
      <br />
      <strong>😴 摸鱼 / 放松 · 深度打盹</strong>
      <br />
      <sub>闲置 3 分钟进入睡眠；键鼠一动立刻惊醒，久坐 45 分钟还会冒气泡提醒休息</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%" valign="top">
      <img src="asset/meme-picked/一二_跳舞.gif" alt="一二跳舞" width="180" />
      <br />
      <strong>🎵 卖萌 / 才艺 · 表情包活起来</strong>
      <br />
      <sub>跳舞、唱跳、比心、拳击、复古装扮，135 张高表现力 GIF 随机轮换</sub>
    </td>
    <td align="center" width="50%" valign="top">
      <img src="asset/meme-picked/布布_上班无聊.gif" alt="布布上班无聊" width="180" />
      <br />
      <strong>💬 气泡与互动反馈</strong>
      <br />
      <sub>点击冒气泡、晃动鼠标吐槽、连续打字触发敲键盘贴纸，全中文气泡渲染</sub>
    </td>
  </tr>
</table>

- **🪶 纯 Rust 原生，不套壳**：只用 Win32 分层窗口（`UpdateLayeredWindow`）直接提交预乘 BGRA 位图，GIF 逐帧解码 + disposal 合成，单 exe 约 0.4 MB，空闲内存约十余 MB。
- **🎨 100+ 张精选一二布布 GIF（当前 135 张）**：`asset/meme-picked` 随仓库分发，开箱即用；支持「全部 / 一二 / 布布 / 一二布布」四种角色池。
- **🖱️ 拖拽 / 抛投物理**：左键拖动自由挪位，松手带初速度飞出，撞屏幕边缘和地面会反弹，落地有摩擦减速；可移动贴纸还会自己在工作区里走动。
- **⌨️ 主动互动（可关）**：全局键鼠输入感知，不记录、不上传任何内容。连续打字 15 秒触发敲键盘贴纸与气泡，停手 8 秒后有收工吐槽；鼠标快速来回晃动、久坐 45 分钟、闲置 3 分钟打瞌睡都会自动响应。
- **🖱️ 右键分类点播**：菜单里按「吃点啥 / 喝点啥 / 双人互动 / 出去玩 / 运动 / 健身 / 日常 / 生活 / 上班 / 学习 / 摸鱼 / 放松 / 卖萌 / 才艺」分组，点哪张播哪张；条目自动去掉文件名末尾序号；只展示当前角色池里有的分类。
- **⚙️ 托盘与窗口基础体验**：鼠标穿透（点击不拦截，托盘右键可恢复）、一键重置位置回主屏右下角、开机自启、多显示器工作区防越界、透明度 7 档调节、窗口置顶 / 隐藏到托盘。
- **🧠 位置记忆**：退出、拖拽落地、抛投停止都会保存坐标；重启后回到原位，屏幕布局变了会自动夹回最近的显示器工作区。

<a id="interactions"></a>
## 交互操作与待机机制

### 桌面交互一览

| 操作方式 | 触发效果 |
| --- | --- |
| **左键单击桌宠** | Q 弹一下并冒随机气泡；同时随机切换到当前角色池的另一个动作 |
| **左键按住拖动** | 自由移动窗口（跨显示器移动也支持）；快速甩动后松手会抛出去 |
| **自由落体 / 抛投** | 受重力下落，撞到当前显示器工作区左右上边界与地面会反弹，落地滚动减速 |
| **右键点击桌宠** | 打开完整菜单：点播动作、换一个动作、角色、大小、透明度、随意走动、主动互动、窗口置顶、鼠标穿透、开机自启、重置位置、藏到托盘、退出 |
| **托盘图标左键** | 显示 / 唤起桌宠 |
| **托盘图标右键** | 显示桌宠、重置位置、鼠标穿透、开机自启、退出 |
| **连续快速打字** | 连续输入达到阈值后切到「上班 / 用电脑 / 思考」类贴纸并冒气泡；停手后冒收工气泡 |
| **快速晃动鼠标** | 冒吐槽气泡并 Q 弹一下（带冷却） |
| **闲置 3 分钟** | 进入睡眠状态，切到睡觉 / 躺平类贴纸；任意键鼠输入唤醒 |
| **持续活跃 45 分钟** | 冒气泡提醒休息，并切到伸懒腰 / 放松类动作 |

### 右键分类点播

| 互动分类 | 代表贴纸 |
| --- | --- |
| **吃点啥** | 布布_吃汉堡、布布_吃泡面、布布_吃薯条、布布_吃西瓜3、一二_吃汉堡2、一二_裹被吃草 |
| **喝点啥** | 一二_喝可乐、一二_喝奶茶、一二_干杯、布布_喝可乐、布布_喝奶茶、布布_喝果汁、布布_喝汤 |
| **双人互动** | 一二布布_抱抱2、一二布布_贴贴9、一二布布_靠头贴贴、一二布布_靠肩睡、一二布布_骑电驴、一二布布_送礼物、一二布布_野餐 |
| **出去玩** | 一二_骑滑板车5、一二_大步流星、一二_酷帅出行3、一二_开车、布布_滑滑板车、布布_钓鱼、布布_走路 |
| **运动 / 健身** | 布布_健身、一二_拳击、一二_跑步小锤、布布_奔跑大锤 |
| **日常 / 生活** | 布布_刷牙、布布_拍照、一二_拍照、一二_泡澡、布布_打电话、一二_点蜡烛 |
| **上班 / 学习** | 布布_上班、布布_上班无聊、一二_用电脑5、一二_看书、布布_思考、布布_拖地、布布_白大褂 |
| **摸鱼 / 放松** | 一二_看戏、一二_摆烂、一二_看手机、一二_追剧、布布_躺平3、布布_躺卧、布布_睡觉6、布布_打游戏 |
| **卖萌 / 才艺** | 一二_卖萌2、一二_比心4、一二_拿仙女棒、一二_跳舞、布布_弹吉他、布布_唱跳、布布_摆摊、布布_宇航员 |

> [!TIP]
> 分类菜单在每次右键时按当前角色池实时生成；切换到「一二」或「布布」后，不会出现另一只角色的点播条目。没有素材的分类会自动隐藏；条目会去掉文件名末尾序号（如 `一二布布_抱抱2` 显示为「抱抱」），同一角色的同名变体合并为一条。

### 待机与动作池

| 阶段 / 场景 | 触发条件 | 行为 |
| --- | --- | --- |
| **常规轮换** | 每隔 10–15 秒（或点播动作播完后） | 从当前角色池随机换图；可移动贴纸在「随意走动」开启时会沿当前显示器工作区溜达 |
| **主动互动** | 连续打字 / 晃动鼠标 / 专注 45 分钟 | 冒气泡并切到对应关键词贴纸，均可在右键菜单里关掉 |
| **睡眠** | 主动互动开启且键鼠闲置 3 分钟 | 切到睡觉 / 躺平类贴纸并保持不动，任意输入唤醒 |
| **角色切换** | 右键「角色」选择 | 先播放一次「一二布布_合作」转场，再进入新角色池 |
| **转场时长** | 每次切换角色 | 读取转场 GIF 自身时长并限制在 600–2500ms，不拖泥带水 |

<a id="settings"></a>
## 右键菜单与系统托盘

<table>
  <tr>
    <td width="50%" valign="top">
      <strong>🖱️ 桌宠右键菜单</strong>
      <ul>
        <li><strong>点播动作</strong>：9 大分类子菜单，点哪张播哪张（条目自动去掉末尾序号）</li>
        <li><strong>换一个动作</strong> / <strong>角色</strong>：全部、一二、布布、一二布布（双人）</li>
        <li><strong>大小</strong>：小 90px / 中 130px / 大 180px / 超大 240px（缩放自动防越界）</li>
        <li><strong>透明度</strong>：100% / 90% / 80% / 70% / 60% / 50% / 40%</li>
        <li><strong>开关项</strong>：随意走动、主动互动、窗口置顶、鼠标穿透、开机自启</li>
        <li><strong>重置位置</strong>：一键回到主屏工作区右下角；<strong>藏到托盘</strong> / <strong>退出</strong></li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <strong>📌 系统托盘菜单（一二头像）</strong>
      <ul>
        <li><strong>显示桌宠</strong>：从托盘恢复显示</li>
        <li><strong>重置位置</strong>：多屏拔插或窗口跑丢时一键归位</li>
        <li><strong>鼠标穿透</strong>：开启后点击、拖拽、右键全部穿透给下层窗口；随时从托盘菜单关闭</li>
        <li><strong>开机自启</strong>：写入当前用户注册表 <code>Run</code> 项，登录后自动启动本 exe</li>
        <li><strong>退出</strong>：保存位置并清理托盘图标</li>
      </ul>
    </td>
  </tr>
</table>

> [!NOTE]
> **本地隐私与配置持久化**：程序只读取系统「上次输入时间」与光标位置来判断打字 / 鼠标晃动 / 闲置，不记录键值、不联网、不上传任何数据。所有偏好设置与坐标自动保存在 `%APPDATA%\一二布布桌宠\rust-config.json`，字段包含 `size / x / y / roam / interact / always_on_top / character / opacity / click_through`，旧版本配置会自动兼容迁移。

<a id="memes"></a>
## 素材与全量表情包

仓库已内置 `asset/meme-picked/` 共 **135 张（100+）**精选一二布布 GIF（约 **17.2 MB**），clone 下来即可直接运行，不需要额外下载任何素材。

| 素材包 | 内容 | 获取方式 |
| --- | --- | --- |
| **`asset/meme-picked/`（已入库）** | 135 张精选 GIF，覆盖一二、布布、一二布布双人三组，程序默认读取这里 | 随仓库 clone 自动获得 |
| **`asset/meme/`（全量包）** | 1180 个文件、约 262 MB 的全量表情包，体积较大不进入 Git 历史 | 到本仓库 **[Releases](../../releases/latest)** 下载 `meme-full.zip`（zip 内已含 `asset/meme/` 层级），解压到项目根目录即可 |
| **`meme-full.zip` 的压缩包** | 约 250 MB，保留 `asset/meme/` 目录结构 | GitHub Release 附件 `meme-full.zip` |

- 程序查找顺序：环境变量 `YIERBUBU_MEME_DIR` → 优先 `asset/meme-picked` → 找不到再回退 `asset/meme`。所以**只装全量包**也能运行。
- 全量包更新方式：下载新版 `meme-full.zip` 覆盖解压到项目根目录（zip 内已带 `asset/meme/` 层级），代码仓库无需改动。
- 自定义表情包：把 `一二_xxx.gif`、`布布_xxx.gif` 或 `一二布布_xxx.gif` 放进 `asset/meme-picked/`（或设置 `YIERBUBU_MEME_DIR`），重启后自动扫描；文件名前缀决定它属于哪个角色。

> [!IMPORTANT]
> 一二布布相关表情包版权归原作者所有，本项目仅用于个人学习与交流，请勿商用；如原作者认为不妥，请联系删除。

<a id="quickstart"></a>
## 本地运行与构建

**普通用户**：到 **[Releases](../../releases/latest)** 下载 `yierbubu-desktop-setup-v0.3.0.exe` 双击安装（默认装到当前用户目录，支持创建桌面快捷方式、可选开机自启、可从开始菜单卸载）；也可以下载 `yierbubu-desktop-win64.zip` 免安装解压即用。

**从源码构建**：前置环境为 **Windows 10/11** + **Rust 工具链（GNU 或 MSVC 均可）**。本仓库开发环境使用 Rust 1.101 GNU 工具链。

```powershell
# 1. 构建（首次约 1 分钟，之后增量约 10 秒）
cargo build --release

# 2. 运行（在项目根目录执行，方便找到 asset 与 build/icon.ico）
.\target\release\yierbubu-desktop.exe
```

也可以直接双击根目录的 `启动桌宠.cmd`，或双击 `构建.cmd` 重新编译。

<details>
<summary>📦 <b>发布版本与 GitHub Releases 打包</b></summary>
<br />

- **exe 不进 Git**：`target/` 与 `output/` 已写入 `.gitignore`，可执行文件和发布压缩包都作为构建产物，通过 GitHub Releases 附件分发；仓库里只保留源码、`asset/meme-picked/` 与 `build/` 图标。
- **一键生成免安装发布包**：运行 `打包发布.cmd`（内部执行 `cargo build --release` 与 `python tools\package_release.py`），会生成 `output\yierbubu-desktop-win64.zip`。压缩包内含 `yierbubu-desktop.exe`、`asset/meme-picked/`（135 张）、`build/icon.ico` 等图标、README 与使用说明；用户下载解压后直接双击 exe 即可运行，不需要安装 Rust。请保持 `asset/meme-picked`、`build/icon.ico` 与 exe 的相对位置不变。
- **生成 Windows 安装包**：安装 Inno Setup 6（`winget install JRSoftware.InnoSetup`）后运行 `制作安装包.cmd`，会生成 `output\yierbubu-desktop-setup-v0.3.0.exe`。安装包为中文向导、每用户安装（无需管理员权限），默认装到 `%LOCALAPPDATA%\Programs\YiErBuBuDesktop`，可选桌面快捷方式与开机自启，带开始菜单和卸载入口。
- 全量表情包打包方式：在项目根目录把 `asset/meme/` 压缩为 `meme-full.zip`（zip 内保留 `asset/meme/` 目录层级），上传到 GitHub Release 附件，命名为 `meme-full.zip`。README 里已写好指向最新 Release 的相对链接，无需再改。
- `asset/meme/` 已忽略，不会误提交 262 MB 大文件；`asset/meme-picked/` 135 张精选 GIF 与 `build/` 下 4 个图标文件随仓库分发。
</details>

<details>
<summary>🗂️ <b>项目结构</b></summary>
<br />

```text
yierbubu-desktop/
├─ src/
│  ├─ main.rs                # 窗口、交互、物理、菜单、配置、托盘
│  ├─ gif_loader.rs          # GIF 解码与 disposal 帧合成
│  └─ render.rs              # 预乘 alpha 双线性采样渲染
├─ Cargo.toml / Cargo.lock   # 纯 Rust 原生 Win32 工程
├─ asset/
│  ├─ meme-picked/           # 135 张精选 GIF（入库）
│  └─ meme/                  # 全量 1180 文件，约 262 MB（本地/Releases）
├─ build/                    # icon.ico / icon.png / icon-256.png / tray.png
├─ docs/
│  ├─ 功能说明.md
│  ├─ 开发与打包.md
│  └─ images/cover.png       # README 封面
├─ tools/
│  ├─ make_icons.py          # 从 一二_卖萌2.gif 生成图标与封面
│  ├─ package_release.py     # 打包免安装绿色版
│  └─ installer/             # Inno Setup 安装脚本与中文语言文件
├─ 启动桌宠.cmd              # 一键启动
├─ 构建.cmd                  # 一键编译
├─ 打包发布.cmd              # 编译并打包绿色版 zip
└─ 制作安装包.cmd            # 编译并生成 Setup 安装包
```
</details>

---

## 版权与致谢

- 角色「一二 & 布布」及表情包版权归原作者所有，本项目为非商业个人学习项目。
- 图标与 README 封面由 `asset/meme-picked/一二_卖萌2.gif` 首帧生成。