## 0.0.6 · 2026-12-08

### ✨ 新功能

- Markdown 表格默认按全宽排版并支持拖拽调整列宽（[#38](https://github.com/DEEIX-AI/plinth/pull/38)）
- 实时 Markdown 写作新增可点击且不标脏原文的文末虚拟空行，并在专注模式下淡化空行（[#71](https://github.com/DEEIX-AI/plinth/pull/71)）
- 在 Markdown 解析中支持 LaTeX 定界符（`\(...\)`、`\[...\]`）与表格公式保护（[#59](https://github.com/DEEIX-AI/plinth/pull/59)）
- 新增侧栏文件悬停预览卡片（正文摘要、修改时间与字数），重设计写作状态栏并新增顶栏常驻设置按钮（[#68](https://github.com/DEEIX-AI/plinth/pull/68), [#70](https://github.com/DEEIX-AI/plinth/pull/70), [#71](https://github.com/DEEIX-AI/plinth/pull/71)）
- 默认开启自动保存与持久标签页，在当前活跃目录内新建笔记，拖入图片自动归档至工作区附件目录，并支持自定义主题字间距
- 新增最近项目、全部保存/重载，以及将带未保存修改与撤销历史的标签页移入新窗口的工作流命令（[#53](https://github.com/DEEIX-AI/plinth/pull/53)）
- 新增 Windows Scoop 安装支持与清单文件（[#28](https://github.com/DEEIX-AI/plinth/issues/28)）
- Windows 安装包默认关联 `.md` 与 `.markdown` 文件并注册文档图标（[#31](https://github.com/DEEIX-AI/plinth/issues/31)）
- 新增 L0 扩展系统（`plinth-ext`）与独立的 `plinth-richtext` 宿主示例（[#60](https://github.com/DEEIX-AI/plinth/pull/60)）

### ⚡ 优化与性能

- 优化 CJK 与网格文本的滚动绘制路径，提升滚动性能（[#12](https://github.com/DEEIX-AI/plinth/issues/12)）
- 取消侧栏文件树横向滚动以固定宽度显示，并更新专注模式图标（[#71](https://github.com/DEEIX-AI/plinth/pull/71)）
- 右侧停靠终端在窗口较窄时自动回退至底部显示（[#70](https://github.com/DEEIX-AI/plinth/pull/70)）
- 拆分独立的 `plinth-markdown` crate，解耦 Markdown 与排版层的依赖（[#57](https://github.com/DEEIX-AI/plinth/pull/57), [#58](https://github.com/DEEIX-AI/plinth/pull/58)）

### 🐛 问题修复

- 修复 Linux Wayland 窗口圆角与外边框绘制协调问题（[#62](https://github.com/DEEIX-AI/plinth/issues/62)）
- 从外观设置中移除无效的状态栏开关（[#63](https://github.com/DEEIX-AI/plinth/issues/63)）
- 修复实时 Markdown 输入法组字与越界滚动导致的排版抖动（[#70](https://github.com/DEEIX-AI/plinth/pull/70)）
- 保留 Markdown 列表中的空行并修复列表空行删除行为（[#38](https://github.com/DEEIX-AI/plinth/pull/38)）
- 在 `plinth-cli` 中保留 CRLF/LF 行尾、UTF-8 BOM 与只读文件权限校验（[#6](https://github.com/DEEIX-AI/plinth/issues/6), [#17](https://github.com/DEEIX-AI/plinth/issues/17)）
- 加固 `plinth-cli` 工作区边界校验，防御相对软链接绕过、Unix 反斜杠文件名以及非常规文件/命名管道阻塞（[#18](https://github.com/DEEIX-AI/plinth/issues/18), [#19](https://github.com/DEEIX-AI/plinth/issues/19), [#20](https://github.com/DEEIX-AI/plinth/issues/20)）
- 修复 `plinth-cli` 大纲行内代码围栏、参数解析与文件锁超时问题（[#45](https://github.com/DEEIX-AI/plinth/pull/45)）
- 加固 ZIP、EPUB、PDF、SVG、图表与代码围栏预览解析器的边界与安全性（[#39](https://github.com/DEEIX-AI/plinth/pull/39)）
- 加固 ConPTY 缓冲写入、OSC 转义校验与 `SIGCHLD` 信号处理（[#44](https://github.com/DEEIX-AI/plinth/pull/44)）
- 加固同步与工作区路径校验、光标/路径安全性及后端 VFS 处理（[#40](https://github.com/DEEIX-AI/plinth/pull/40)）
- 修复备份退出丢失、Windows 终端注入、Pandoc 死锁及文档预览崩溃问题（[#46](https://github.com/DEEIX-AI/plinth/pull/46)）
- 后台保存大型 GB18030 文件时保留外部修改，并修复批量保存锁与正则替换边界问题（[#53](https://github.com/DEEIX-AI/plinth/pull/53)）

[下载与安装说明](https://github.com/DEEIX-AI/plinth/releases/tag/v0.0.6)

## 0.0.5 · 2026-12-06

### ✨ 新功能

- 通过左侧手柄选择、拖拽重排并转换 Markdown 块，移动时保留原文行尾和未触及的代码块
- 属性面板支持嵌套列表与对象，并可通过 YAML 代码块导入和导出字段
- 表格支持行列手柄操作，正文支持双链与斜杠补全、实时公式预览与图片灯箱查看
- 在「文件与同步」中管理云盘文件夹（索引时跳过仅在线文件、自动合并互不重叠的修改），支持 Git、GitHub、S3 兼容存储或 WebDAV 作为可选同步后端
- 通过桌面端或 CLI 导入 Notion、飞书导出包、Word 文档与 Markdown；支持导出 PDF、HTML、图片或 Markdown 包并保存常用导出预设

### ⚡ 优化与性能

- 加快长列表实时预览的响应与渲染速度
- 改善编辑器与预览中多语言字形排版和双向文字显示

[下载与安装说明](https://github.com/DEEIX-AI/plinth/releases/tag/v0.0.5)

## 0.0.4 · 2026-12-05

### ✨ 新功能

- 重设计主题设置：可分别选择浅色与深色主题，随机生成并预览主题后保存为自定义主题，并内置三浅三深共六套主题

### ⚡ 优化与性能

- 首页文件夹卡片过长标题改为末尾省略，保留开头名称（[#7](https://github.com/DEEIX-AI/plinth/issues/7)）
- 改善「快速打开」次要文本对比度（[#8](https://github.com/DEEIX-AI/plinth/issues/8)）以及 `Plinth Day` 主题链接对比度（[#10](https://github.com/DEEIX-AI/plinth/issues/10)）
- 更新应用图标与官网域名

### 🐛 问题修复

- 分离 Mermaid 流程图中的双向箭头并对齐回边节点（[#9](https://github.com/DEEIX-AI/plinth/issues/9)）
- 恢复 macOS IDEA 键位方案下用 `Command-P` 打开快速打开面板（[#11](https://github.com/DEEIX-AI/plinth/issues/11)）
- 将行编辑命令限制在 Markdown 代码围栏内，不跨越围栏边界（[#13](https://github.com/DEEIX-AI/plinth/issues/13)）
- 保留 `$5–$10` 等货币金额中的美元符号，不再误解析为行内公式（[#14](https://github.com/DEEIX-AI/plinth/issues/14)）
- 向 Markdown 表格单元格粘贴多行纯文本时保留在同一单元格内（[#15](https://github.com/DEEIX-AI/plinth/issues/15)）
- 优化任务列表逐级退出缩进（子项保留在原父项下）、空行及引用内空行的光标与输入法跟随，以及聚焦单元格时按字面显示标题和任务标记（[#21](https://github.com/DEEIX-AI/plinth/pull/21)）
- 为 macOS 红绿灯窗口按钮与侧栏切换按钮之间增加外边距

[下载与安装说明](https://github.com/DEEIX-AI/plinth/releases/tag/v0.0.4)

## 0.0.3 · 2026-12-04

### ✨ 新功能

- 在正文中直接编辑 Markdown 表格，支持增删行列、按列排序、复制或清空选中单元格区域，以及大表格键盘导航按需读取行
- 支持通过代码块语言徽章或输入起始围栏选择代码语言（[#4](https://github.com/DEEIX-AI/plinth/pull/4)）
- 新增 macOS 原生菜单栏（显示当前生效快捷键）、重新组织桌面设置，并支持调整 Markdown 字间距
- 桌面端与 CLI 保存共用工作区写入锁，且归属记录保存失败时 CLI 会报告正文最新修订号
- 官网更新「声音与声学工作台」示例（英文版位于 `/`，简体中文版位于 `/zh`），支持按屏幕像素密度渲染

### ⚡ 优化与性能

- 笔记卡片和搜索预览显示表头与列对齐，更快恢复最近访问的目录，并保持附件预览加载时的文件名稳定
- 优化启动主页布局、图标与标题分隔线
- 将「连接 Agent」移至实验性功能，并移除 Telegram 连接器（[#1](https://github.com/DEEIX-AI/plinth/pull/1)）

### 🐛 问题修复

- 允许为单独打开的 Markdown 文件展示大纲视图（[#5](https://github.com/DEEIX-AI/plinth/pull/5)）
- 修复 Markdown 表格列内图片的缩放显示（[#3](https://github.com/DEEIX-AI/plinth/pull/3)）
- 搜索索引更新期间保留新近编辑的笔记，避免从搜索结果中漏掉

[下载与安装说明](https://github.com/DEEIX-AI/plinth/releases/tag/v0.0.3)

## 0.0.2 · 2026-12-03

### ✨ 新功能

- 扩展 Markdown 实时排版输入规则，并支持含引用链接文档的局部增量解析
- 新增 7 种 Mermaid 图表原生渲染及 Markdown 代码块完整语法高亮
- 新增 `.plinth/` 工作区规范、字级 AI 内容归属界面与 Agent 设置，并在 macOS 应用及 DMG 包中内置 `plinth-cli`
- 新增性能 HUD、macOS 默认 `.md` 文件关联、侧栏工作区底栏、扁平视图/大纲切换以及工作区菜单中的「设置」入口
- 新增 `plinth-web` WebAssembly 实时画布展示

### ⚡ 优化与性能

- 新增 macOS `CALayer` 硬件光标叠加层以提升光标渲染流畅度
- 移除旧版 Git 界面、SSH/WSL、Vim 与十六进制编辑模块，进一步聚焦本地优先的 Markdown 写作体验

### 🐛 问题修复

- 修复实时 Markdown 编辑中空行方向键跳转与列表插入连行问题
- 修复 macOS 硬件光标 Y 轴翻转以及 `wasm32` 线程/VFS 兼容性问题

[下载与安装说明](https://github.com/DEEIX-AI/plinth/releases/tag/v0.0.2)

## 0.0.1 · 2026-12-02

Plinth 首个公开版本面向 macOS、Linux 和 Windows，提供本地优先的 Markdown 写作工作区。

### ✨ 新功能

- 打开现有目录并在笔记库中浏览文件，笔记以普通 Markdown 文件形式保存在原处
- 支持实时排版、YAML 属性、双链、公式与图表写作
- 支持搜索笔记标题与正文，并在工作区内预览参考文件

[下载与安装说明](https://github.com/DEEIX-AI/plinth/releases/tag/v0.0.1)
