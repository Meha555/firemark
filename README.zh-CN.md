<div align="right">
  <details>
    <summary>🌐 语言</summary>
    <div>
      <div align="center">
        <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=en">English</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=zh-CN">简体中文</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=zh-TW">繁體中文</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=ja">日本語</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=ko">한국어</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=hi">हिन्दी</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=th">ไทย</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=fr">Français</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=de">Deutsch</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=es">Español</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=it">Italiano</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=ru">Русский</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=pt">Português</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=nl">Nederlands</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=pl">Polski</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=ar">العربية</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=fa">فارسی</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=tr">Türkçe</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=vi">Tiếng Việt</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=id">Bahasa Indonesia</a>
        | <a href="https://openaitx.github.io/view.html?user=Vitruves&project=firemark&lang=as">অসমীয়া</a>
      </div>
    </div>
  </details>
</div>

<p align="center">
  <img src="assets/img/firemark.png" alt="firemark" width="200">
</p>

<h1 align="center">firemark</h1>

<p align="center">一个快速、单二进制文件的图片与 PDF 水印工具。使用 Rust 编写。</p>

## 为什么要给文档加水印？

每年都有数百万人成为身份欺诈的受害者，而这一切往往始于一次简单的文档交换。一个常见场景：你在寻找出租的公寓。房东——或者冒充房东的人——要求你提供身份证复印件、工资单或税务通知。你把未标记的文档发了过去。随后“房东”消失，你的文档被用来开设银行账户、申请贷款，或以你的名义伪造身份。

为你发出的每一份文档添加水印，是最有效的防御手段。一层可见的覆盖文字，例如 **“发送至 XYZ 机构——2026 年 3 月——仅限租房申请使用”**，能让这份文档无法被用于任何其他用途。一旦泄露，你也能准确知道它来自何处。

firemark 让这一切变得轻松：一条命令，任意图片或 PDF，17 种视觉样式，抗编辑的加密底纹图案，以及针对整个文件夹的批量处理。

<p align="center">
  <img src="assets/img/paycheck-firemark-comparison.png" alt="水印前后对比" width="800">
  <br>
  <em>水印前后——一条命令，文档即可追溯、可察觉篡改。</em>
</p>

## 安装

预编译二进制（Linux 与 macOS，x86_64 与 arm64）——将最新版本下载到 `~/.local/bin`：

```bash
curl -fsSL https://raw.githubusercontent.com/Vitruves/firemark/main/install.sh | sh
```

Windows 二进制文件随每个 [release](https://github.com/Vitruves/firemark/releases) 附带。

从 [crates.io](https://crates.io/crates/firemark)：

```bash
cargo install firemark
```

从源码安装：

```bash
git clone https://github.com/Vitruves/firemark.git
cd firemark
cargo install --path .
```

生成一个优化后的单二进制文件（约 5 MB）。

## 快速开始

```bash
# 为单张图片添加水印
firemark photo_id.png -m "Flat rental — SCI Dupont — March 2026"

# 为 PDF 添加水印
firemark tax_notice.pdf -m "CONFIDENTIAL" -s "Do not distribute"

# 递归地为整个文件夹添加水印
firemark ./documents/ -R -m "Sent to Agency X" -t stamp

# 预览而不写出文件
firemark id_card.jpg -m "Draft" -n
```

输出默认保存在输入文件旁，命名为 `{name}-watermarked.{ext}`。
使用 `-o` 设置显式输出路径，或使用 `-S` 设置自定义后缀。

## 水印类型

| Flag | 样式 | 描述 |
|---|---|---|
| `diagonal` | 对角网格 | 全页重复的对角文字（默认） |
| `stamp` | 印章 | 带双边框的大型居中印章 |
| `stencil` | 模板 | 全宽军事模板字体 |
| `typewriter` | 打字机 | 等宽打字机文字 |
| `handwritten` | 签名 | 带下划线的手写风格签名 |
| `redacted` | 遮盖 | 全宽黑色遮盖条 |
| `badge` | 盾徽 | 安全盾牌/徽章图案 |
| `ribbon` | 缎带 | 对角角落缎带横幅 |
| `seal` | 封章 | 圆形公证式封章 |
| `frame` | 边框 | 全页装饰边框 |
| `tile` | 平铺 | 密集统一的文字网格 |
| `mosaic` | 马赛克 | 随机散布的文字 |
| `weave` | 编织 | 交错的斜向编织纹理 |
| `ghost` | 幽灵 | 超细腻的浮雕文字 |
| `watercolor` | 水彩 | 柔和的模糊晕染效果 |
| `noise` | 噪点 | 带像素噪点的做旧文字 |
| `halftone` | 半调 | 以半调网点呈现的文字 |

```bash
firemark doc.pdf -t stamp -m "CONFIDENTIAL" --border --color red
```

## 安全底纹

firemark 叠加了受钞票防伪特征启发的加密底纹图案。这些精细的几何图案极难被图像编辑器移除。

| 样式 | 描述 |
|---|---|
| `guilloche` | 正弦波包络带（默认） |
| `rosette` | 螺旋图加角落玫瑰曲线 |
| `crosshatch` | 细腻的斜向菱形网格 |
| `border` | 波浪嵌套安全边框 |
| `lissajous` | 参数化李萨如图形 |
| `moire` | 同心圆干涉条纹 |
| `spiral` | 阿基米德螺旋漩涡 |
| `mesh` | 六边形蜂窝网格 |
| `plume` | 散布在表面的流动羽毛状曲线 |
| `constellation` | 由精细几何网连接的星形节点 |
| `ripple` | 随机原点发出的重叠椭圆波前 |
| `full` | 组合全部图案 |
| `none` | 关闭底纹 |

```bash
firemark id.png -m "Rental application" --filigrane moire
firemark id.png -m "Rental application" --filigrane none   # 关闭
```

## 抵御 AI 移除的加固

默认情况下，每次渲染都是非确定性的。firemark 应用通用的渲染后扰动（透明度抖动、亚像素颜色噪声、边缘微点、稀疏幽灵像素）以及每个渲染器的随机化，使得即使使用相同设置，也不会有两个输出在像素上完全相同。这让 AI 视觉模型无法学习出可预测的模式来消除水印。

此外，默认还会嵌入对抗性的提示注入条带，以迷惑 AI 水印移除工具。如果你不想要可见的提示文字，可以使用 `--no-anti-ai` 关闭：

```bash
firemark doc.png -m "CONFIDENTIAL" --no-anti-ai
```

## 常用选项

```
-m, --main-text           主水印文字
-s, --secondary-text      次要文字行
-t, --type                水印样式（见上方表格）
-o, --output              输出文件路径
-S, --suffix              自定义输出后缀（默认："watermarked"）
-c, --color               颜色——名称或 #RRGGBB（默认：blue）
-O, --opacity             不透明度 0.0–1.0（默认：0.5）
-r, --rotation            旋转角度（度）（默认：-45）
-p, --position            center、top-left、top-right、bottom-left、bottom-right、tile
-f, --font                字体名称或 .ttf/.otf 文件路径
-I, --image               叠加一张图片作为水印
    --qr-data             嵌入带自定义数据的二维码
    --qr-code-position    二维码位置（默认：center）
    --qr-code-size        二维码尺寸（像素）（默认：auto）
    --border              在水印周围绘制边框
    --shadow              添加投影
    --filigrane           安全底纹样式（默认：guilloche）
    --no-anti-ai          关闭对抗性提示注入（默认开启）
```

完整的 70 多个 flag 列表请参阅 [`CLI.md`](CLI.md)。

## PDF 选项

```
    --pages           要添加水印的页面（例如 1,3-5 或 "all"）
    --skip-pages      要跳过的页面
    --behind          将水印置于内容之后
    --no-flatten      保持图层分离（默认展平）
    --dpi             渲染分辨率（默认：150）
```

## 批量处理

```bash
# 处理文件夹中的所有图片和 PDF
firemark ./inbox/ -m "INTERNAL" -t tile

# 递归，8 线程，自定义后缀
firemark ./docs/ -R -j 8 -m "Draft" -S draft

# 试运行——列出将要处理的内容
firemark ./docs/ -R -m "Draft" -n
```

已加水印的文件（匹配后缀）会在重新运行时自动跳过。

## 配置文件

将选项保存到 TOML 文件中，避免重复输入 flag。完整示例见
[`examples/config/firemark.toml`](examples/config/firemark.toml)，其中包含两个预设：**ultra-secure**（密集平铺、完整底纹、二维码追溯、剥离元数据）和 **light**（简单的对角文字，无额外功能）。

```toml
# 全局默认值
main_text = "CONFIDENTIAL"
secondary_text = "{author} — {date}"
watermark_type = "diagonal"
color = "#1a3c6e"
opacity = 0.45
font_weight = "bold"
filigrane = "guilloche"
border = true

[preset.ultra-secure]
main_text = "CONFIDENTIAL — {author}"
watermark_type = "tile"
color = "#CC0000"
opacity = 0.6
filigrane = "full"
anti_ai = true
qr_data = "firemark://{author}/{timestamp}/{uuid}"
strip_metadata = true

[preset.light]
main_text = "COPY"
watermark_type = "diagonal"
color = "#555555"
opacity = 0.3
filigrane = "none"
anti_ai = false
```

```bash
firemark doc.pdf --config firemark.toml
firemark doc.pdf --config firemark.toml --preset ultra-secure
firemark doc.pdf --config firemark.toml --preset light
firemark doc.pdf --save-preset mypreset    # 保存当前 flags
firemark --list-presets                     # 列出可用的预设
```

## 格式支持

| 格式 | 输入 | 输出 |
|---|---|---|
| PNG | 支持 | 支持 |
| JPEG | 支持 | 支持 |
| PDF | 支持 | 支持 |
| WebP | 支持 | 支持 |
| TIFF | 支持 | 支持 |

支持跨格式转换（例如 `firemark photo.webp -o out.pdf`）。

## 许可证

MIT
