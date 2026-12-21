**[打开 P_Logic 练习页面](https://zzzagreus.github.io/p_Logic/)**

<video src="docs/assets/P_Logic-intro.mp4" controls width="800" preload="metadata"></video>

# P_Logic

**[English](README.en.md) | 简体中文**

P_Logic 是一个使用 Rust 编写的命题逻辑内核。项目已覆盖从线性符号、合式公式到证明核对的基础流程，并提供通用的递归结构 `Parts` 作为公式树、规则和证明的统一表示。

> 项目仍处于早期开发阶段。当前证明检查支持公理、公式前提规则（如 MP）及递归子推导收束；多假设候选的复杂回溯策略仍待完善。
>
> 当前版本：**1.0.0**。下一次更新方向：**视觉方案**。

## 开发说明

本项目由用户主导开发，由 **Kimi K3.1Pro** 辅助完成。AI 负责重复性代码，以及所采用模式已在项目中出现过的代码；**核心函数的工作流均由用户本人实现**。完全由 AI 代工的函数或独立代码块会标注 `Written by K3.1Pro`。

## 当前功能

- 命题字母、可选下标、否定、蕴含和括号的数据表示。
- 有序 `Expression` 的创建、随机生成、读取、修改和显示。
- 使用 `from_String()` 解析表达式文本。
- 使用 `check_Formula()` 验证合式公式，同时生成线性表示和树表示。
- 通用递归 `Parts` 的读取、压缩、展开、层数统计和浅层/深层匹配。
- TXT 规则库解析，支持公理、公式前提和递归子规则。
- Proof / Line 文本解析、前行引用和规则编号引用。
- 使用共享绑定表完成前提匹配、模式替换和结论核对。
- 公理及公式前提规则的完整证明检查。

## 模块结构

```text
m_Item      —— Letter / Prop / Item
m_Parts     —— Part / Parts，通用递归结构，不含文法知识
m_Formula   —— Expression / Formula / check_Layer / check_Formula
m_Proof     —— 规则库、Proof / Line、绑定、替换与证明核对
```

依赖关系保持单向：

```text
m_Item ← m_Parts ← m_Formula ← m_Proof
```

常用导入：

```rust
use p_Logic::m_Formula::Expression;
use p_Logic::m_Parts::{Part, Parts};
use p_Logic::m_Proof::{check_Proof, parse_Rule_Library, Proof};
```

## 环境要求

- Rust 1.85 或更新版本，支持 Rust 2024 edition。
- Cargo。
- 当前第三方依赖：`rand = "0.9"`，用于随机表达式生成。

## 构建与运行

```bash
cargo run
cargo test --all-targets
```

当前行为验证主要集中在 `src/main.rs` 的示例和断言中；`cargo test` 会构建并运行测试目标，独立 Rust 单元测试仍待补充。

## 前端

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
cd frontend
npm ci
npm run wasm
npm run dev
```

然后访问 `http://127.0.0.1:8000/`。React 前端资源位于 `frontend/public/assets`，包括预置教材、23 道习题和 24 条规则。草稿使用 sessionStorage，完成证明与完成标记使用 localStorage。

## 表达式与公式

`Expression` 是有序的 `Vec<Item>` 包装，本身不保证内容合法。合式公式由 `check_Formula()` 检查。

```rust
use p_Logic::m_Formula::Expression;

fn main() -> Result<(), String> {
    let expression = Expression::from_String(&"¬(p→q)".to_string())?;
    let formula = expression.check_Formula()?;

    assert_eq!(formula.display(), "¬(p→q)");
    let tree = formula.to_Parts();
    assert!(tree.len() > 0);
    Ok(())
}
```

`Formula` 私有保存：

```text
expr: Expression  —— 表面线性形式
tree: Parts       —— 已验证的树形结构
```

它通过只读 `Deref` 使用 `Expression` 的 `len/get/as_slice/display/Index` 等操作，没有 `DerefMut`，也不会开放修改接口。`to_Parts()` 返回内部树的独立克隆。

有效示例：

```text
p
¬p
p→q
((p→q)→r)
¬(p→q)
```

无效示例：

```text
空字符串
(¬p
¬p)
C(¬p)
(p)
()
AB
```

## 核心设计：用 Parts 统一 WFF、Rule 与 Proof

`Parts` 是项目共用的**有序递归容器**。它只描述“一个叶子，或另一组 Parts”，不包含公式文法：

```text
Part_as_Item(Item)   —— 叶子：Atom、¬、→ 等符号
Part_as_Parts(Parts) —— 节点：一组新的 Parts
```

统一结构的好处是：公式树、规则模式和证明行不必各自发明一套树类型。具体读写、匹配和替换操作可在后续文档展开，这里只看结构。

### 一个 WFF 就是一棵 Parts

```text
公式：A→(B→A)

Parts
├── Part_as_Item(Atom(A))
├── Part_as_Item(Arrow)
└── Part_as_Parts(Parts)
    ├── Part_as_Item(Atom(B))
    ├── Part_as_Item(Arrow)
    └── Part_as_Item(Atom(A))
```

`Expression` 保存线性表面形式；通过 `check_Formula` 后，`Formula` 同时保存线性形式与这棵树。

### 一个 Rule 仍然是 Parts

以 MP 为例：

```text
A→B, A ⊢ B
```

它按约定摆成“前提盒 + 结论”：

```text
Parts
├── Part_as_Parts(前提盒 Parts)
│   ├── Part_as_Parts(A→B 的 Parts)
│   └── Part_as_Parts(A 的 Parts)
└── Part_as_Parts(B 的 Parts)
```

子规则只是把某个前提继续替换为同形的“前提盒 + 结论”，因此可以递归嵌套。模式只记录被收束的假设，Γ 不需要另造结构。

### 一个 Proof 还是 Parts

证明是若干行的有序序列；每行是“正文 + 引用”。例如：

```text
p→q
p
q | 1,2,MP
```

结构上是：

```text
Proof Parts
├── Part_as_Parts(Line 1：正文 p→q + 空引用)
├── Part_as_Parts(Line 2：正文 p + 空引用)
└── Part_as_Parts(Line 3：正文 q + 引用 Parts[前提序列, MP 规则])
```

其中正文是已验证公式的 Parts，前提序列仍由公式树组成，终结规则也是 Parts。

**统一的是承载结构，不是取消文法边界。**`check_Formula`、`check_Rule`、`check_Proof` 仍分别负责公式、规则和推导的合法性；`Parts` 本身不需要知道它们各自的文法。

## 规则库

规则库使用一个 TXT 文档作为事实来源。条目以 `[编号]` 开始，空行分隔：

```text
[MP]
A, A→B ⊢ B

[Ax1]
⊢ A→(B→A)

[→I]
(A ⊢ B) ⊢ A→B
```

规则语法：

```text
规则 = 前提1, 前提2, ... ⊢ 结论
前提 = 公式 | (子规则)
公理 = ⊢ 公式
```

解析规则库：

```rust
let library = parse_Rule_Library(rule_text)?;
```

每个公式都会经过 `from_String + check_Formula`，每条规则还会经过 `check_Rule`。子规则可以任意递归嵌套并入库。

## 证明文本与核对

文本约定：

- 换行分隔证明行。
- `|` 分隔正文与引用。
- 英文逗号分隔引用条目。
- 行号从 `1` 开始，只能引用当前行之前的行。
- 无引用行视为前提行。

下面的证明使用 MP：

```text
p
p→q
q | 1,2,MP
```

完整核对示例：

```rust
use p_Logic::m_Proof::{check_Proof, parse_Rule_Library, Proof};

fn main() -> Result<(), String> {
    let library = parse_Rule_Library("[MP]\nA, A→B ⊢ B")?;
    let proof = Proof::from_String("p\np→q\nq | 1,2,MP", &library)?;
    check_Proof(&proof)?;
    Ok(())
}
```

核对过程包括：

1. 兑现前行和规则编号引用。
2. 对正文、引用前提和规则公式执行双重验证。
3. 每行新建绑定表，按顺序核对全部前提。
4. 同一变量多次出现时必须保持一致。
5. 使用 `substitute` 替换结论模式，并与本行正文进行 `==` 比较。
6. 空前提公理先以结论模式对正文建立绑定表，再执行替换核对。

错误通过 `Result` 返回；证明解析和核对错误会附带行号。

## 当前边界与后续工作

- 子推导支持沿引用递归展开、段内复核和 Γ 剥离；多假设、多候选的复杂回溯策略仍待完善。
- 段推导引用格式和 Γ 上下文尚未实现。
- 跨章节引用可见性尚未定义。
- 受控定理库管理及证明通过后的自动入库尚未实现。
- 波兰表示转换尚未实现。
- 更详细的 `first_mismatch` 诊断接口尚未实现。

接口名称和行为仍可能在早期开发过程中调整。

## 项目结构

```text
p_Logic/
├── Cargo.toml
├── Cargo.lock
├── src/
│   ├── lib.rs          # 各模块及核心实现
│   └── main.rs         # 示例与行为断言
├── frontend/
│   ├── public/assets/  # 教材、习题与规则库
│   ├── public/pkg/     # 自动同步的 WASM 文件
│   └── src/            # React 前端源码
├── README.md           # 中文说明
├── README.en.md        # English documentation
└── P_Logic文档.md      # 与中文 README 同步
```
