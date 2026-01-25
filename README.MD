# Solana 数据存储 DApp (Solana Save Data)

本项目演示了如何在 Solana 链上存储自定义数据。项目包含两个主要部分：

1.  **pxsol-ss**: 基于 Rust 开发的 Solana 智能合约（Program），负责处理链上存储逻辑（创建账户、扩容、写入数据）。
2.  **solana-client-app**: 基于 Rust (Axum) 的 Web 客户端，提供图形化界面与合约进行交互（读写数据）。

## 目录结构

*   `pxsol-ss/`: 智能合约源代码
*   `solana-client-app/`: Web 客户端源代码

## 前置条件
一键安装脚本

curl --proto '=https' --tlsv1.2 -sSfL https://solana-install.solana.workers.dev | bash

检查版本：
 rustc --version && solana --version && anchor --version && surfpool --version

rustc 1.92.0 (ded5c06cf 2025-12-08)

solana-cli 3.0.10 (src:96c3a851; feat:3604001754, client:Agave)

anchor-cli 0.32.1

surfpool 1.0.0

## 1. 智能合约 (pxsol-ss)

### 编译合约

进入合约目录并使用 Solana 构建工具进行编译：

```bash
cd pxsol-ss
cargo build-sbf -- -Znext-lockfile-bump  
```
如果有报错：

降版本，一个一个降，降一个编译一下

cargo update -p blake3 --precise 1.5.5

cargo update toml_parser --precise 1.0.5

cargo update -p indexmap --precise 2.2.6

cargo update borsh-derive@1.6.0 --precise 1.5.1

*注：编译成功后，生成的二进制文件位于 `target/deploy/pxsol_ss.so`。*

### 部署合约

1.  **配置网络**：建议先在 Devnet (开发网) 或 Localhost (本地测试网) 上进行测试。
    ```bash
    # 设置为 Devnet
    solana config set --url https://api.devnet.solana.com
    ```

2.  **准备钱包**：确保你有一个有余额的钱包（用于支付部署费用）。
    ```bash
    # 如果没有钱包，创建一个
    solana-keygen new -o ~/.config/solana/id.json
    # 领取测试币 (仅限 Devnet/Testnet)
    solana airdrop 2
    ```

3.  **执行部署**：
    ```bash
    solana program deploy ./target/deploy/pxsol_ss.so   --program-id  ./target/deploy/pxsol_ss-keypair.json
    ```

4.  **获取 Program ID**：
    部署成功后，终端会输出 `Program Id: <你的合约地址>`。**请复制这个地址**，稍后在 Web 客户端中需要填入。

### 更新合约

如果你修改了 `lib.rs` 的代码并希望更新链上的程序：

1.  重新编译代码：`cargo build-sbf  -- -Znext-lockfile-bump `
2.  再次运行部署命令：

    ```bash
    solana program deploy ./target/deploy/pxsol_ss.so   --program-id  ./target/deploy/pxsol_ss-keypair.json
    ```

    *Solana CLI 会自动检测 `target/deploy/` 目录下的密钥对文件，如果该密钥对对应的是已部署的程序，CLI 会执行**升级**操作而不是重新部署。*

## 2. Web 客户端 (solana-client-app)

这是一个后端渲染的 Web 服务，它会在本地启动一个 HTTP 服务器。

### 启动服务

1.  进入客户端目录：
    ```bash
    cd solana-client-app
    ```

2.  运行程序：
    ```bash
    cargo run
    ```

3.  服务启动后，终端会显示：
    ```
    Web 服务已启动: http://127.0.0.1:3000
    ```

### 使用说明

1.  打开浏览器访问 http://127.0.0.1:3000。
2.  在页面中配置参数：
    *   **RPC URL**: 选择与你部署合约时一致的网络（如 Devnet）。
    *   **Program ID**: 填入部署合约时获得的 Program ID。
    *   **Keypair Path**: 填入你本地钱包私钥文件的**绝对路径**（例如 `/home/asdtiang/.config/solana/id.json`）。服务端将使用此私钥签署交易。
3.  输入想要存储的文本，点击 **"写入数据"**。
4.  写入成功后，点击 **"读取数据"** 验证链上内容。

## 实用命令


程序参考网址： https://learnblockchain.cn/article/23105?course_id=94

https://learnblockchain.cn/article/23104?course_id=94


获取配置：solana config get

solana区块链网络，其实就是不同的集群对外暴露的url。主要是

solana config set --url mainnet-beta #设置为主网络

solana config set --url devnet #设置为开发网络

solana config set --url localhost #设置为本地网络

solana config set --url testnet #设置为测试网络


简写命令如下，其实就是 u (url) 加上网络的首写字母：

solana config set -um # For mainnet-beta

solana config set -ud # For devnet

solana config set -ul # For localhost

solana config set -ut # For testnet

## 效果图


![写入数据](./write-data.png)
![读取数据](./read-data.png)    