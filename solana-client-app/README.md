# Solana Web 客户端

这是一个基于 Rust (Axum) 和 Web 技术实现的 Solana 客户端，用于在 Solana 链上存储和读取数据。它是Web 版本。

## 功能

-   通过 Web 界面与 Solana 链进行交互。
-   **写入数据**: 将用户输入的字符串数据存储到链上一个由程序派生地址 (PDA) 管理的账户中。
-   **读取数据**: 从指定的 PDA 账户中读取并显示存储的数据。
-   支持连接到不同的 Solana 网络 (本地、开发网、测试网、主网)。

## 技术栈

-   **后端**: Rust, Axum (Web 框架), Tokio (异步运行时)
-   **Solana**: `solana-client`, `solana-sdk`
-   **前端**: 原生 HTML, CSS, JavaScript (由 Axum 后端直接提供)

## 使用说明

### 1. 环境准备

在开始之前，请确保你已经安装了以下工具：

-   **Rust 和 Cargo**: https://www.rust-lang.org/tools/install
-   **Solana CLI**: https://docs.solana.com/cli/install
    -   安装后，你需要创建一个钱包文件，程序默认会使用 `~/.config/solana/id.json`。你可以通过 `solana-keygen new` 创建。

### 2. 编译项目

克隆或下载本项目代码后，在项目根目录运行以下命令来编译项目：

```bash
cargo build --release
```

### 3. 运行服务

编译成功后，运行以下命令启动 Web 服务：

```bash
cargo run --release
```

服务启动后，你会在终端看到以下输出：
`Web 服务已启动: http://127.0.0.1:3000`

### 4. 使用 Web 界面

1.  打开你的浏览器，访问 http://127.0.0.1:3000。
2.  你会看到一个简单的操作界面，包含以下字段：
    -   **RPC URL**: 选择你要连接的 Solana 网络。如果在本机运行了 `solana-test-validator`，请选择“本地 (Local)”。
    -   **Program ID**: 输入你要交互的链上程序的 ID。默认值 `4woqVWi1pV2tB5sM5y8upxVcz5qqYSVwbdEN5C4fUYuM` 是一个示例程序 ID。
    -   **Keypair Path (服务端路径)**: 输入运行此服务的机器上 Solana 钱包 `id.json` 文件的 **绝对路径**。这是执行交易和支付 gas 费的账户。
    -   **存储数据**: 输入你想要存储到链上的文本。
3.  **操作**:
    -   点击 **写入数据 (Write)** 按钮，程序会将“存储数据”字段的内容发送到链上。
    -   点击 **读取数据 (Read)** 按钮，程序会从链上读取并显示与你的 Keypair 关联的 PDA 账户中存储的数据。
4.  **查看日志**:
    -   所有操作的详细步骤、签名和结果都会实时显示在下方的日志区域。

## 注意事项

-   **安全**: `keypair_path` 指向的是服务端的本地文件。这意味着任何能够访问此 Web 服务的人都可以使用你的密钥进行操作。**请勿将此服务暴露在公网上**，仅限本地开发和测试使用。
-   **链上程序**: 此客户端需要一个与之匹配的链上程序来处理数据存储逻辑。本客户端的逻辑是基于一个特定的 PDA 推导方案 (`"my_pda"` + `payer_pubkey`) 和指令数据格式。