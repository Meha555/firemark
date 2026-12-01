# firemark — CLI 参考

> 一个快速、灵活的水印工具，用于图片和 PDF，使用 Rust 编写。

```
firemark <input> [options]
```

`<input>` 可以是单个文件或文件夹路径。支持的输入格式：`.jpg`/`.jpeg`、`.png`、`.pdf`、`.webp`、`.tif`/`.tiff`。

---

## 目录

- [输入 / 输出](#输入--输出)
- [水印类型](#水印类型)
- [内容与模板](#内容与模板)
- [字体排版](#字体排版)
- [位置与布局](#位置与布局)
- [样式与外观](#样式与外观)
- [PDF 专用](#pdf-专用)
- [输出质量](#输出质量)
- [配置与预设](#配置与预设)
- [通用选项](#通用选项)
- [模板变量](#模板变量)
- [类型参考](#类型参考)
- [示例](#示例)
- [依赖 crate](#依赖-crate)

---

## 输入 / 输出

| Flag | 描述 |
|---|---|
| `<input>` | 输入文件或文件夹 *（必填）* |
| `-o, --output <path>` | 输出文件路径。支持的扩展名：`.jpg`、`.jpeg`、`.png`、`.pdf`、`.webp`、`.tif`、`.tiff` |
| `-S, --suffix <suffix>` | 将后缀追加到输出文件名：`{name}-{suffix}.ext`。在省略 `-o` 或使用 `-R` 时生效 |
| `-R, --recursive` | 递归处理文件夹 |
| `-j, --jobs <n>` | 批量处理的并行工作线程数（默认：CPU 数量） |
| `--overwrite` | 覆盖已存在的输出文件而不提示 |
| `-n, --dry-run` | 预览操作而不写出任何文件 |

---

## 水印类型

```
-t, --type <type>
```

控制水印的**视觉设计样式**。默认：`diagonal`。

### 文字样式

| 值 | 描述 |
|---|---|
| `diagonal` | 经典斜角文字，横跨整个页面 |
| `stamp` | 圆形或矩形边框内的粗体文字，如同印章 |
| `stencil` | 块状、镂空风格的字形 |
| `typewriter` | 等宽字体，略微不均匀，复古质感 |
| `handwritten` | 草书/手写体字体 |
| `redacted` | 黑色条带，文字透过或在下方可见，如同被审查的文档 |

### 形状样式

| 值 | 描述 |
|---|---|
| `badge` | 填充形状内的文字：圆形、六边形或缎带 |
| `ribbon` | 横跨角落的对角横幅（适合搭配 `--position top-right`） |
| `seal` | 圆形浮雕封章——主文字居中，次要文字在外圈 |
| `frame` | 重复文字构成环绕整个页面边距的边框 |

### 图案 / 重复样式

| 值 | 描述 |
|---|---|
| `tile` | 文字或图片以规则网格重复铺满整页 |
| `mosaic` | 平铺，但每个实例带有轻微随机旋转和偏移 |
| `weave` | 斜向交替排列的文字行，如同纺织品或布料图案般错落 |

### 效果样式

| 值 | 描述 |
|---|---|
| `ghost` | 极低不透明度的单一居中标记，带细腻的浮雕质感 |
| `watercolor` | 柔和、模糊的边缘，带色彩晕染效果 |
| `noise` | 带颗粒或畸变纹理叠加的文字 |
| `halftone` | 以网点图案呈现文字或图片 |

---

## 内容与模板

| Flag | 描述 |
|---|---|
| `-m, --main-text <text>` | 主水印文字（默认：`"firemark"`） |
| `-s, --secondary-text <text>` | 位于主文字下方或周围的次要文字（默认：`{timestamp}`） |
| `-I, --image <path>` | 用作水印或与水印组合的图片文件路径 |
| `--qr-data <string>` | 编码为二维码水印的数据（URL、纯文本等） |
| `--qr-code-position <pos>` | 二维码位置：`center` \| `top-left` \| `top-right` \| `bottom-left` \| `bottom-right`（默认：`center`） |
| `--qr-code-size <px>` | 二维码尺寸（像素）（默认：根据图片尺寸自动缩放） |
| `--template <string>` | 使用变量的完整文字模板（见[模板变量](#模板变量)） |

---

## 字体排版

| Flag | 描述 |
|---|---|
| `-f, --font <name\|path>` | 字体名称或 `.ttf` / `.otf` 文件路径（默认：内置无衬线字体） |
| `--font-size <pt>` | 字号（磅）（默认：按画布自动缩放） |
| `--font-weight <weight>` | `thin` \| `light` \| `regular` \| `bold` \| `black`（默认：`regular`） |
| `--font-style <style>` | `normal` \| `italic`（默认：`normal`） |
| `--letter-spacing <px>` | 字符间距（像素）（默认：`0`） |

---

## 位置与布局

| Flag | 描述 |
|---|---|
| `-p, --position <pos>` | 放置位置：`center` \| `top-left` \| `top-right` \| `bottom-left` \| `bottom-right` \| `tile`（默认：`center`） |
| `-r, --rotation <degrees>` | 旋转角度，例如 `-45` 或 `30`（默认：`-45`） |
| `--margin <px>` | 非平铺时的边缘留白（像素）（默认：`20`） |
| `--scale <0.0–1.0>` | 水印尺寸相对于画布宽度的比例（默认：`0.4`） |
| `--tile-spacing <px>` | 使用 `--type tile` 或 `mosaic` 时平铺块之间的间距（默认：`80`） |
| `--tile-rows <n>` | 强制指定平铺行数（在垂直方向上覆盖 `--tile-spacing`） |
| `--tile-cols <n>` | 强制指定平铺列数（在水平方向上覆盖 `--tile-spacing`） |
| `--offset <x,y>` | 相对于锚点位置的手动像素偏移，例如 `10,-5`（默认：`0,0`） |

---

## 样式与外观

| Flag | 描述 |
|---|---|
| `-c, --color <color>` | 水印颜色——命名颜色（`red`、`gray`、…）或十六进制 `#RRGGBB`（默认：`#808080`） |
| `-O, --opacity <0.0–1.0>` | 水印整体不透明度（默认：`0.5`） |
| `-b, --background <pattern>` | 水印背后的背景图案：`none` \| `grid` \| `dots` \| `lines` \| `crosshatch`（默认：`none`） |
| `--bg-color <color>` | 背景图案颜色（默认：`#CCCCCC`） |
| `--bg-opacity <0.0–1.0>` | 背景图案不透明度（默认：`0.15`） |
| `--blend <mode>` | 混合模式：`normal` \| `multiply` \| `screen` \| `overlay` \| `soft-light`（默认：`normal`） |
| `--border` | 在水印文字或图片周围绘制边框/轮廓 |
| `--border-color <color>` | 边框颜色（默认：与 `--color` 相同） |
| `--border-width <px>` | 边框描边宽度（像素）（默认：`1`） |
| `--border-style <style>` | 边框线型：`solid` \| `dashed` \| `dotted`（默认：`solid`） |
| `--shadow` | 为水印添加投影 |
| `--shadow-color <color>` | 阴影颜色（默认：`#000000`） |
| `--shadow-offset <x,y>` | 阴影偏移（像素）（默认：`2,2`） |
| `--shadow-blur <px>` | 阴影模糊半径（像素）（默认：`4`） |
| `--shadow-opacity <0.0–1.0>` | 阴影不透明度（默认：`0.4`） |
| `--invert` | 以相对于下方画布的反色渲染水印 |
| `--grayscale` | 强制以灰度渲染水印，忽略 `--color` |
| `--filigrane <style>` | 加密安全叠加：`full` \| `guilloche` \| `rosette` \| `crosshatch` \| `border` \| `lissajous` \| `moire` \| `spiral` \| `mesh` \| `plume` \| `constellation` \| `ripple` \| `none`（默认：`guilloche`） |

---

## PDF 专用

| Flag | 描述 |
|---|---|
| `--pages <range>` | 要添加水印的页面——例如 `1`、`1,3,5`、`2-6`、`1,3-5,8` 或 `all`（默认：`all`） |
| `--skip-pages <range>` | 明确跳过的页面，使用相同的范围语法 |
| `--layer-name <name>` | PDF 可选内容组（OCG）图层的名称（默认：`"Watermark"`） |
| `--no-flatten` | 关闭图层展平（出于安全考虑，默认展平图层，使水印不可移除） |
| `--behind` | 将水印置于现有 PDF 内容之后 |

---

## 输出质量

| Flag | 描述 |
|---|---|
| `-q, --quality <1–100>` | JPEG 输出质量（默认：`90`） |
| `--dpi <n>` | 栅格格式的输出 DPI 分辨率（默认：`150`） |
| `--strip-metadata` | 从输出文件中剥离 EXIF 和 XMP 元数据 |
| `--png-compression <0–9>` | PNG 压缩级别（默认：`6`） |
| `--color-profile <path>` | 在输出中嵌入 ICC 颜色配置文件 |

---

## 配置与预设

| Flag | 描述 |
|---|---|
| `--config <path>` | 从 TOML 配置文件加载选项 |
| `--preset <name>` | 使用配置文件中定义的命名预设（例如 `--preset draft`） |
| `--save-preset <name>` | 将当前 flags 保存为配置文件中的命名预设 |
| `--list-presets` | 列出配置文件中所有可用的预设 |
| `--show-config` | 打印解析后的配置（合并文件 + flags）并退出 |

### `firemark.toml` 示例

```toml
[preset.draft]
watermark_type = "stamp"
main_text = "DRAFT"
color = "#FF0000"
opacity = 0.4
rotation = -30
border = true

[preset.confidential]
watermark_type = "tile"
main_text = "CONFIDENTIAL"
secondary_text = "{date}"
color = "#808080"
opacity = 0.25
tile_spacing = 120
rotation = -45
filigrane = "rosette"
```

---

## 通用选项

| Flag | 描述 |
|---|---|
| `-v, --verbose` | 打印每个文件的详细进度和操作信息 |
| `--quiet` | 抑制除错误之外的所有输出（与 `-v` 冲突） |
| `--log <path>` | 除了 stdout 之外，将日志输出写入文件 |
| `--no-color` | 关闭彩色终端输出 |
| `-V, --version` | 打印版本信息并退出 |
| `-h, --help` | 打印帮助信息并退出 |

---

## 模板变量

可在 `--main-text`、`--secondary-text` 或 `--template` 中使用这些变量：

| 变量 | 解析结果 |
|---|---|
| `{timestamp}` | 处理时的完整 ISO 8601 日期时间，例如 `2026-03-07T14:30:00Z` |
| `{date}` | 仅日期，例如 `2026-03-07` |
| `{time}` | 仅时间，例如 `14:30:00` |
| `{filename}` | 不含扩展名的源文件名，例如 `report_v2` |
| `{ext}` | 源文件扩展名，例如 `pdf` |
| `{author}` | 当前操作系统用户名 |
| `{hostname}` | 机器主机名 |
| `{page}` | 当前页码 *（仅 PDF）* |
| `{total_pages}` | 总页数 *（仅 PDF）* |
| `{uuid}` | 每个文件生成一次的随机 UUID，例如 `f47ac10b-58cc…` |
| `{counter}` | 批量输出中自动递增的整数（例如 `001`、`002`、…） |

---

## 类型参考

`--type` 与兼容 flag 的快速搭配指南：

| 类型 | 推荐 flag |
|---|---|
| `diagonal` | `--rotation -45`、`--scale 0.6`、`--opacity 0.3` |
| `stamp` | `--border`、`--rotation 0`、`--font-weight bold` |
| `stencil` | `--font-weight black`、`--letter-spacing 4`、`--opacity 0.5` |
| `typewriter` | `--font <等宽字体路径>`、`--font-style normal` |
| `handwritten` | `--font <手写字体路径>`、`--rotation -5` |
| `redacted` | `--color #000000`、`--opacity 1.0`、`--pages` |
| `badge` | `--border`、`--color`、`--scale 0.2`、`--position bottom-right` |
| `ribbon` | `--position top-right`、`--color`、`--font-weight bold` |
| `seal` | `--main-text`、`--secondary-text`（外圈文字）、`--scale 0.35` |
| `frame` | `--font-size`、`--letter-spacing`、`--opacity 0.2` |
| `tile` | `--tile-spacing`、`--rotation -45`、`--opacity 0.2` |
| `mosaic` | `--tile-spacing`、`--rotation`（基础角度，随机 ±15°） |
| `weave` | `--tile-rows`、`--tile-cols`、`--opacity 0.25` |
| `ghost` | `--opacity 0.05–0.15`、`--blend overlay`、`--scale 0.7` |
| `watercolor` | `--color`、`--opacity 0.4`、`--shadow --shadow-blur 12` |
| `noise` | `--color`、`--opacity 0.5` |
| `halftone` | `--color`、`--scale 0.5` |

---

## 示例

```bash
# 在 PDF 上平铺斜向 "CONFIDENTIAL" 水印
firemark report.pdf -t tile -m "CONFIDENTIAL" -r -45 -O 0.3 -o out.pdf

# 红色印章式 "DRAFT"，旋转并带边框
firemark brief.pdf -t stamp -m "DRAFT" -c "#FF0000" -r -30 --border -o brief-draft.pdf

# 带后缀批量处理文件夹，4 个并行任务
firemark ./docs -R -t diagonal -m "INTERNAL" -S watermarked -j 4

# 外圈带作者名的封章，位于右下角
firemark photo.png -t seal -m "© Acme Corp" -s "{author} · {date}" -p bottom-right -o signed.png

# 除封面外所有页面添加幽灵水印
firemark deck.pdf -t ghost -m "PREVIEW" --skip-pages 1 --opacity 0.08 -o deck-preview.pdf

# 使用 logo 图片的马赛克水印
firemark presentation.pdf -t mosaic -I logo.png --tile-spacing 100 -O 0.2 -o presentation-wm.pdf

# 链接到验证 URL 的二维码水印
firemark invoice.pdf -t badge --qr-data "https://verify.example.com/abc123" -p bottom-right -o invoice-verified.pdf

# 使用已保存的配置预设
firemark draft_v2.pdf --preset confidential --pages 1,3-5 -o final.pdf

# 带时间戳的打字机水印，并剥离元数据
firemark scan.jpg -t typewriter -m "SCANNED" -s "{timestamp}" --strip-metadata -o scan-wm.jpg

# 将当前 flags 保存为可复用的预设
firemark dummy.pdf -t stamp -m "APPROVED" -c "#00AA00" --border --save-preset approved
```

---
