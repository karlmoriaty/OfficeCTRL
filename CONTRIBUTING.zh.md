# 为 cmd_op 贡献代码

> English / 英文主文件: [CONTRIBUTING.md](./CONTRIBUTING.md)

> 你必须遵守下面两条规则。代码风格、依赖、测试、文档由维护者在 merge 之后通过
> follow-up commit 处理 —— 不用操心。

## 招募共同维护者

cmd_op 目前由一人维护。为了压低 review 延迟、覆盖更多模块，现在招募 1–2 位
共同维护者。

**最需要人手的地方**

- **核心（.NET / OOXML）** —— `src/cmd_op/Handlers/` 下的 Word / Excel /
  PowerPoint handler；bug 修复需要附带可复现的命令序列。
- **SDK** —— `sdk/node` 与 `sdk/python`：resident pipe 客户端、`diff`/PDF
  辅助函数、`ServeClient`。
- **CI 与发布工程** —— `.github/workflows/`：构建、npm/PyPI/MCP 发布、
  smoke 测试。
- **文档与示例** —— `docs/`、`examples/` 以及各语言 README。
- **Issue 分诊** —— 复现报告、打标签、确认或关闭重复 issue。

**投入要求**

- 每周约 2–4 小时；你负责的范围内，issue 和 PR 尽量在几天内回复。
- 中英文均可。

**如何开始**

1. 挑一个 [`good first issue`](https://github.com/karlmoriaty/office-command-operate/labels/good%20first%20issue)，
   或在[招募帖](https://github.com/karlmoriaty/office-command-operate/discussions/1)
   里说明你想接手的模块。
2. 在该模块提交一到两个 PR。
3. 申请该模块的 review 权限；经过几次稳定的 review 后，会被加为该模块的
   maintainer。

**共同维护者意味着什么**

- 按模块授予 commit/review 权限，release notes 中署名，并对该模块的路线图有
  发言权。
- npm、PyPI、MCP registry 的发布凭据只会在长期可靠贡献之后共享 —— 它们是账号
  级密钥，不是荣誉徽章。
- 低流程：不需要 CLA，不需要基金会手续，全程 Apache-2.0。

## Rule 1: 一个 PR 只做一件不可再拆的事

一个 PR 必须包含且仅包含一个 feature 或一个 bug 修复,而且这个单元不能再被拆分。
如果你的改动可以被拆成多个每个都有独立价值的部分,就拆成多个 PR 分别提交。

### 自检

提交前,先让你的 AI 做一次拆分分析:

> "分析下面这一坨 diff,它能不能拆成多个独立的 PR,每个都可以独立 merge 或独立
> revert?如果可以,列出来。"

如果回答是"可以,N 个 PR",就先拆再提。

### Examples

**✅ 可以作为一个 PR 的 bug** —— 单一根因,单一修复
- `图片只指定 width 时 height fallback 错了`
- `body 级 find: 锚点抛 ArgumentException`
- `AddParagraph --index N 在 body 含 table 时偏移`

**✅ 可以作为一个 PR 的 feature** —— 单一 coherent 能力
- `query ole: 列出所有嵌入的 OLE 对象及其 ProgID 和尺寸`
- `set wrap/hposition/vposition on floating pictures`

**❌ 必须拆** —— 多个独立改动被打包
- `修图片索引 bug + 加 OLE 检测 + 加 HTML heading 编号`
  → 3 个 PR,零共享代码
- `加 OLE 对象检测 + 加 EMF→PNG 转换`
  → 2 个 PR,两个独立 layer
- `加自动宽高比 + 修索引 off-by-one + 修行距裁剪`
  → 3 个 PR,三个不相关的根因

**🤔 可拆可不拆** —— 默认选拆
- `加一个 helper 函数 + 第一处调用者`
  → 1 或 2 个 PR;helper 有独立复用价值就拆
- `加 read 支持 + 加 write 支持(同一属性)`
  → 1 或 2 个 PR;希望 read 先被 vet 就拆

## Rule 2: 每个 PR 必须附带可验证的验证方法

在 PR description 或关联 issue 里写清楚:reviewer 怎么才能验证你的改动真的有效。

### Bug 修复 PR —— 至少给出一种(按优先顺序)

1. **cmd_op 命令序列**,展示改动前的错误输出和改动后的正确输出
2. **shell 或 python 脚本**,能复现 bug、在修复后干净退出
3. **权威文档引用**,说明正确行为应该是什么样(OOXML spec、Microsoft / ECMA
   文档等)
4. **截图** —— 仅当 bug 纯粹是视觉问题时

### Feature PR —— 至少包含

- **一张截图**,展示 feature 实际效果(Word / Excel / PowerPoint 窗口、HTML
  预览、或终端输出)
- 可选:一段 shell 命令序列说明如何触发这个 feature

### Examples

**Bug 修复 —— 命令序列格式(最理想):**

```bash
# Before my fix:
cmd_op create test.docx
cmd_op add test.docx /body --type picture --prop "path=photo-2x1.png" --prop "width=10cm"
cmd_op query test.docx picture
# → height: "10.2cm"  ❌ 错(硬编码 4 英寸 fallback)

# After my fix:
cmd_op create test.docx
cmd_op add test.docx /body --type picture --prop "path=photo-2x1.png" --prop "width=10cm"
cmd_op query test.docx picture
# → height: "5.0cm"   ✓ 对(根据 2:1 像素比例自动计算)
```

**Feature —— 截图格式(最理想):**

> **标题自动编号(从 style chain 解析)**
>
> Before: ![heading-before.png] (纯 "Chapter One",无编号)
> After:  ![heading-after.png]  ("1. Chapter One",带自动编号 span)
>
> 如何触发:
> ```bash
> cmd_op create demo.docx
> cmd_op add demo.docx /body --type paragraph --prop "style=Heading1" --prop "text=Chapter One"
> cmd_op watch demo.docx
> ```

## 版本号与发布规则

所有发布产物——CLI 正式版、npm 包装器(`cmd_op`)、Node SDK
(`cmd-op-sdk`、`cmd-op-sdk`)、Python SDK
(`cmd-op-sdk`)——共用同一个版本号，遵循同一条规则：

- **格式:** `n.n.n`，每一段都是 **0-9 的单个数字**，永远不允许出现两位数。
- **每次发布**末位加一: `1.2.4` → `1.2.5`。
- **满十进一**: `1.2.9` → `1.3.0`，`1.9.9` → `2.0.0`。
- **Tag:** GitHub Release 的 tag 为 `v` + 版本号，如 `v1.2.4`。
- 预发布测试构建可以带后缀(如 `1.2.5-test`)，正式发布不带。

发布流程:

1. 把 `src/cmd_op/cmd_op.csproj`、`npm/package.json`(含 lock)、
   `sdk/node/package.json`(含 lock)、`sdk/python/pyproject.toml` 的版本
   改到下一个版本号。
2. 如果重新生成了 help 文档，同步 `docs/` 里的 `vX.Y.Z` 标注。
3. 提交并推送到 `main`，然后给该提交打 `vX.Y.Z` tag 并推送 tag。
4. `build.yml` 会校验 tag 与 `<Version>` 完全一致，然后启动六平台构建；
   其生成的 draft Release 发布后触发 `publish-npm.yml`。
5. SDK 版本随各自路径的 push 自动发布(见 `publish-sdk.yml` /
   `publish-pypi.yml`)。

三个发布 workflow 和构建 workflow 都会拒绝不符合
`^[0-9]\.[0-9]\.[0-9]$` 的版本号。

## 如果你不遵守这两条规则

维护者保留以下两种处理方式。

### Option A —— 拒绝并要求重新提交(首选)

维护者关闭 PR,留一条指向本 guide 的 comment,请你按规则拆分后重新提交。

**你的 credit:** PR 完全归你,重新提交成功后仍然拿 **"Merged"** badge。

### Option B —— Cherry-pick 有价值的部分(最后手段)

如果你的 PR 里有一部分明显有价值、值得保留,维护者会用 `git cherry-pick` 直接把
这些 commit 摘到 `main`,然后关闭原 PR。

**你的 credit:**
- `git cherry-pick` 保留原作者,所以 `git log` 和 `git blame` 里那些代码行仍然
  显示你是作者。
- 维护者创建的 reconcile commit message 会附带
  `Co-authored-by: <you> <your-email>` trailer,GitHub 贡献图会把它算进你的
  contribution。
- **但原 PR 会显示为 "Closed" 而不是 "Merged"**。
