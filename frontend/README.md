# P_Logic 前端

React + TypeScript + Vite 前端，通过 WebAssembly 调用项目根目录的 Rust 内核。规则解析、绑定和证明核对不在 JavaScript 中重复实现。

## 启动

在项目根目录准备好 Rust、wasm-pack 和 `wasm32-unknown-unknown` 后：

```bash
cd frontend
npm ci
npm run wasm
npm run dev
```

访问：`http://127.0.0.1:8000/`。

- `npm run wasm`：构建根目录 `pkg/` 并同步到 `public/pkg/`。
- `npm run build`：执行 TypeScript 检查与生产构建。
- `public/assets/`：教材 PDF、23 道习题和 24 条规则。
- 草稿存入 sessionStorage；完成证明和完成标记存入 localStorage。
- 支持中英文切换；正文按 Enter 进入引用，再按 Enter 新建下一行。
- 可用定理逐行排列，显示编号与公式内容，支持按编号或公式搜索，并可临时隐藏。
- 正文按 Tab 插入两个空格；空行按 Delete/Backspace 删除该行并回到上一行末尾。
- 可用定理逐行排列，并可临时隐藏。

## 验证

```bash
npm run build
```

内核回归测试在项目根目录执行：

```bash
cargo test --all-targets
```
