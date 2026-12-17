# P_Logic

**[English](README.en.md) | 简体中文**

P_Logic 是一个使用 Rust 编写的命题逻辑项目。当前实现了命题符号、逻辑项和线性表达式的基础数据结构，以及创建、读取、修改和格式化显示等操作。

> 项目处于早期开发阶段。当前 `Expression` 是有序的符号容器，不会检查表达式是否为合式公式；字符串解析、公式检查和证明检查尚未实现。

## 开发说明

本项目由用户主导开发，由 **Kimi K3.1Pro** 辅助完成。AI 负责重复性代码，以及所采用模式已在项目中出现过的代码；**核心函数的工作流均由用户本人实现**。

## 当前功能

- 使用 `Letter` 表示 `A`～`Z` 和 `a`～`z`，大小写字母是不同变体。
- 使用 `Prop` 表示带可选非负整数下标的原子命题，例如 `A`、`a_1`。
- 使用 `Item` 表示原子命题、否定号、蕴含号和括号。
- 使用 `Expression` 按顺序保存 `Item`。
- 支持安全读取、索引读取、切片读取和表达式内容替换。
- 将表达式格式化为字符串，例如 `A→B_1`、`(¬a)`。
- 不依赖第三方 Rust crate。

## 数据模型

原子命题按照以下层次组装：

```text
Letter → Prop → Item::Atom → Expression
```

否定号、蕴含号和括号也分别表示为独立的 `Item`，因此一个 `Expression` 可以包含任意有序的 `Item` 序列。

### `Letter`

`Letter` 包含 52 个英文字母变体。使用 `Letter::from_char()` 创建：

```rust
let letter = p_Logic::m_Item::Letter::from_char('A')?;
```

非英文字母会返回 `Err`。该接口的返回类型为 `Result<Letter, String>`。

### `Prop`

`Prop` 由以下两部分组成：

- `letter`：一个 `Letter`。
- `subscript`：一个 `Option<usize>`；`Some(n)` 表示下标，`None` 表示无下标。

字段为私有字段，通过 `Prop::set()` 创建，通过 `letter()` 和 `subscript()` 读取。当前没有修改已有 `Prop` 的接口。

### `Item`

| 变体 | 含义 | 显示形式 |
|---|---|---|
| `Atom(Prop)` | 原子命题 | 字母及可选下标 |
| `Neg` | 否定 | `¬` |
| `Arrow` | 蕴含 | `→` |
| `LeftB` | 左括号 | `(` |
| `RightB` | 右括号 | `)` |

可以使用枚举变体直接构造，也可以使用 `Item::new_Atom()`、`Item::new_Neg()` 等构造函数。对应的 `is_Atom()`、`is_Neg()` 等方法用于判断类型。

### `Expression`

`Expression` 内部保存 `Vec<Item>`，并提供：

- `new()`：创建空表达式。
- `set(Vec<Item>)`：从已有的项序列创建表达式。
- `push(&Item)`：在末尾添加一项。
- `len()`、`is_empty()`：查询长度和空状态。
- `get()`：安全读取元素或切片，失败时返回 `None`。
- `as_slice()`：读取完整切片。
- `display()`：转换为逻辑符号字符串。
- `Index`、`IndexMut`：使用 `[]` 读取或修改元素及切片。

`Expression` **只负责保存顺序，不负责验证语法**。例如 `A→B` 和 `¬→B` 都可以被保存和显示。

## 环境要求

- 支持 Rust 2024 edition 的 Rust 工具链（Rust 1.85 或更新版本）。
- Cargo 随标准 Rust 工具链一同安装。

## 运行项目

进入项目目录后，运行当前 `src/main.rs` 中的演示：

```bash
cargo run
```

编译并运行测试目标：

```bash
cargo test --all-targets
```

目前测试命令可以成功执行，但项目中尚未编写自动化测试用例。

## 使用示例

下面的完整示例展示当前公开 API 的基本用法：

```rust
use p_Logic::m_Expression::Expression;
use p_Logic::m_Item::{Item, Letter, Prop};

fn main() -> Result<(), String> {
    let a = Prop::set(&Letter::from_char('A')?, None);
    let b1 = Prop::set(&Letter::from_char('B')?, Some(1));

    let expression = Expression::set(vec![
        Item::new_Atom(&a),
        Item::new_Arrow(),
        Item::new_Atom(&b1),
    ]);

    println!("{}", expression.display());
    Ok(())
}
```

输出：

```text
A→B_1
```

## 读取与修改表达式

### 安全读取

```rust
let first = expression.get(0);       // Option<&Item>
let slice = expression.get(0..2);    // Option<&[Item]>
let all = expression.as_slice();     // &[Item]
```

区间采用 `start..end`，不包含 `end`。下标或区间无效时，`get()` 返回 `None`。

### 索引读取

```rust
let first = &expression[0];
let slice = &expression[0..2];
```

`[]` 与 Rust 切片的索引行为一致，越界时会 panic。位置不确定时应优先使用 `get()`。

### 添加与替换

```rust
let mut expression = Expression::new();
expression.push(&Item::new_Neg());
expression.push(&Item::new_Atom(&a));
expression[0] = Item::new_LeftB();
```

也可以通过切片替换一段长度相同的内容：

```rust
let mut expression = Expression::set(vec![
    Item::new_Atom(&a),
    Item::Arrow,
    Item::new_Atom(&b1),
]);

expression[0..3].copy_from_slice(&[
    Item::new_Atom(&b1),
    Item::Arrow,
    Item::new_Atom(&a),
]);

assert_eq!(expression.display(), "B_1→A");
```

`copy_from_slice()` 要求两侧长度一致，否则会 panic；它不会增加或删除元素。

## 项目结构

```text
p_Logic/
├── Cargo.toml          # 包信息与依赖配置
├── Cargo.lock          # Cargo 锁文件
├── src/
│   ├── lib.rs          # 核心数据结构与接口
│   └── main.rs         # 当前 API 的演示程序
├── README.md           # 中文说明
├── README.en.md        # English documentation
└── P_Logic文档.md      # 早期项目说明
```

## 后续规划

源码注释中包含以下开发方向，它们目前均不是可用功能：

- 字符串到 `Expression` 的解析。
- 使用 `check_Formula()` 检查合式公式。
- 转换为波兰表示。
- 证明行、引用与证明检查。

接口名称和行为可能在早期开发过程中调整。
