// 引入 Axum Web 框架的相关模块，用于构建 HTTP 服务
use axum::{
    extract::Json,
    response::{Html, IntoResponse},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
// 引入 Solana RPC 客户端
use solana_client::rpc_client::RpcClient;
// 引入 Solana SDK 核心组件
use solana_sdk::{
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    signature::{read_keypair_file, Signer},
    system_program, sysvar,
    transaction::Transaction,
};
use solana_transaction_status::{option_serializer::OptionSerializer, UiTransactionEncoding};
use std::net::SocketAddr;
use std::str::FromStr;

// 铸造请求参数
#[derive(Deserialize)]
struct MintRequest {
    rpc_url: String,
    program_id: String,
    keypair_path: String, // 权限账号 Keypair 路径
    amount: u64,
}

// 转账请求参数
#[derive(Deserialize)]
struct TransferRequest {
    rpc_url: String,
    program_id: String,
    sender_keypair_path: String, // 发送方 Keypair 路径
    receiver_address: String,    // 接收方钱包地址
    amount: u64,
}

// 余额查询请求参数
#[derive(Deserialize)]
struct BalanceRequest {
    rpc_url: String,
    program_id: String,
    address: String, // 查询的钱包地址 (会自动推导 PDA)
}

// 通用响应结构体
#[derive(Serialize)]
struct ApiResponse {
    success: bool,
    message: String,
    logs: Vec<String>,
}

// 嵌入的 HTML 页面
const HTML_CONTENT: &str = r#"
<!DOCTYPE html>
<html lang="zh-CN">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Solana 泰铢币客户端</title>
    <style>
        body { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif; max-width: 800px; margin: 0 auto; padding: 20px; background-color: #f9f9f9; }
        .container { background: white; padding: 30px; border-radius: 8px; box-shadow: 0 2px 10px rgba(0,0,0,0.1); }
        h1 { text-align: center; color: #333; }
        .form-group { margin-bottom: 15px; }
        label { display: block; margin-bottom: 5px; font-weight: 600; color: #555; }
        input[type="text"], input[type="number"] { width: 100%; padding: 10px; border: 1px solid #ddd; border-radius: 4px; box-sizing: border-box; font-size: 14px; }
        select { width: 100%; padding: 10px; border: 1px solid #ddd; border-radius: 4px; box-sizing: border-box; font-size: 14px; background-color: white; }
        .section { border: 1px solid #eee; padding: 20px; border-radius: 6px; margin-bottom: 20px; background: #fff; }
        .section h3 { margin-top: 0; border-bottom: 1px solid #eee; padding-bottom: 10px; color: #007bff; }
        button { width: 100%; padding: 12px; cursor: pointer; background-color: #007bff; color: white; border: none; border-radius: 4px; font-size: 16px; transition: background 0.2s; margin-top: 10px; }
        button:hover { background-color: #0056b3; }
        button:disabled { background-color: #ccc; cursor: not-allowed; }
        #logs { background: #1e1e1e; color: #d4d4d4; padding: 15px; border-radius: 4px; height: 300px; overflow-y: auto; white-space: pre-wrap; font-family: monospace; margin-top: 20px; font-size: 13px; }
        .log-entry { margin-bottom: 2px; }
    </style>
</head>
<body>
    <div class="container">
        <h1>Solana 泰铢币客户端</h1>
        
        <div class="form-group">
            <label>RPC URL:</label>
            <select id="rpc_url">
                <option value="http://127.0.0.1:8899">本地 (Local)</option>
                <option value="https://api.devnet.solana.com">开发 (Devnet)</option>
                <option value="https://api.testnet.solana.com">测试 (Testnet)</option>
                <option value="https://api.mainnet-beta.solana.com">主网 (Mainnet)</option>
            </select>
        </div>
        <div class="form-group">
            <label>Program ID:</label>
            <input type="text" id="program_id" value="6M8yodXBGkEJ8RJmkNChfBs4gym1obKZwNFQw5QcGqio">
        </div>

        <div class="section">
            <h3>铸造 (Mint)</h3>
            <div class="form-group">
                <label>权限账号 Keypair 路径 (Authority):</label>
                <input type="text" id="mint_keypair" value="/home/asdtiang/.config/solana/id.json">
            </div>
            <div class="form-group">
                <label>铸造金额:</label>
                <input type="number" id="mint_amount" value="1000">
            </div>
            <button id="btnMint" onclick="handleAction('mint')">铸造代币</button>
        </div>

        <div class="section">
            <h3>转账 (Transfer)</h3>
            <div class="form-group">
                <label>发送方 Keypair 路径 (Sender):</label>
                <input type="text" id="transfer_keypair" value="/home/asdtiang/.config/solana/id.json">
            </div>
            <div class="form-group">
                <label>接收方地址 (Receiver Pubkey):</label>
                <input type="text" id="transfer_receiver" placeholder="BEgU91K9KRs6McuXoKJdDhGJSvsLymgo6dvUhkeHcK7N">
            </div>
            <div class="form-group">
                <label>转账金额:</label>
                <input type="number" id="transfer_amount" value="100">
            </div>
            <button id="btnTransfer" onclick="handleAction('transfer')" style="background-color: #28a745;">转账代币</button>
        </div>

        <div class="section">
            <h3>查询余额 (Read Balance)</h3>
            <div class="form-group">
                <label>查询地址 (Wallet Pubkey):</label>
                <input type="text" id="balance_address" placeholder="输入要查询的钱包地址">
            </div>
            <button id="btnBalance" onclick="handleAction('balance')" style="background-color: #17a2b8;">查询余额</button>
        </div>

        <div id="logs"></div>
    </div>

    <script>
        const logDiv = document.getElementById('logs');
        
        function appendLog(msg) {
            const div = document.createElement('div');
            div.className = 'log-entry';
            div.textContent = msg;
            logDiv.appendChild(div);
            logDiv.scrollTop = logDiv.scrollHeight;
        }

        function clearLog() {
            logDiv.innerHTML = "";
        }

        async function handleAction(action) {
            const btns = document.querySelectorAll('button');
            btns.forEach(b => b.disabled = true);
            
            clearLog();
            appendLog(`🚀 开始执行: ${action}...`);

            let payload = {
                rpc_url: document.getElementById('rpc_url').value,
                program_id: document.getElementById('program_id').value,
            };

            if (action === 'mint') {
                payload.keypair_path = document.getElementById('mint_keypair').value;
                payload.amount = parseInt(document.getElementById('mint_amount').value);
            } else if (action === 'transfer') {
                payload.sender_keypair_path = document.getElementById('transfer_keypair').value;
                payload.receiver_address = document.getElementById('transfer_receiver').value;
                payload.amount = parseInt(document.getElementById('transfer_amount').value);
            } else if (action === 'balance') {
                payload.address = document.getElementById('balance_address').value;
            }

            try {
                const res = await fetch(`/api/${action}`, {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify(payload)
                });
                const data = await res.json();
                
                if (data.logs && data.logs.length > 0) {
                    data.logs.forEach(l => appendLog(l));
                }
                
                if (data.success) {
                    appendLog("✅ " + data.message);
                } else {
                    appendLog("❌ " + data.message);
                }
            } catch (e) {
                appendLog("❌ 请求失败: " + e);
            } finally {
                btns.forEach(b => b.disabled = false);
            }
        }
    </script>
</body>
</html>
"#;

#[tokio::main]
async fn main() {
    // 构建路由
    let app = Router::new()
        .route("/", get(index))
        .route("/api/mint", post(mint_handler))
        .route("/api/transfer", post(transfer_handler))
        .route("/api/balance", post(balance_handler));

    // 启动服务器
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Web 服务已启动: http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// 首页处理函数
async fn index() -> Html<&'static str> {
    Html(HTML_CONTENT)
}

// 铸造处理函数
async fn mint_handler(Json(req): Json<MintRequest>) -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(move || -> (bool, String, Vec<String>) {
        let mut logs = Vec::new();
        let run = |logs: &mut Vec<String>| -> anyhow::Result<()> {
            let client = RpcClient::new(&req.rpc_url);
            logs.push(format!("req.rpc_url: {}", String::from(&req.rpc_url)));

            let program_id = Pubkey::from_str(&req.program_id)
                .map_err(|e| anyhow::anyhow!("无效的 Program ID: {}", e))?;
            let payer = read_keypair_file(&req.keypair_path)
                .map_err(|e| anyhow::anyhow!("无法读取 Keypair 文件: {}", e))?;

            // 推导 PDA
            let (pda_pubkey, _) = Pubkey::find_program_address(
                &[&payer.pubkey().to_bytes()],
                &program_id,
            );

            logs.push(format!("Authority: {}", payer.pubkey()));
            logs.push(format!("Authority PDA: {}", pda_pubkey));
            logs.push(format!("Mint Amount: {}", req.amount));

            // 构建指令数据: 0x00 + amount(u64 big endian)
            let mut data = vec![0x00];
            data.extend_from_slice(&req.amount.to_be_bytes());

            // 构建账户列表
            let accounts = vec![
                AccountMeta::new(payer.pubkey(), true), // Authority (Signer)
                AccountMeta::new(pda_pubkey, false),    // PDA (Writable)
                AccountMeta::new_readonly(system_program::id(), false),
                AccountMeta::new_readonly(sysvar::rent::ID, false),
            ];

            let instruction = Instruction::new_with_bytes(program_id, &data, accounts);
            let recent_blockhash = client.get_latest_blockhash()?;
            let transaction = Transaction::new_signed_with_payer(
                &[instruction],
                Some(&payer.pubkey()),
                &[&payer],
                recent_blockhash,
            );

            let signature = client.send_and_confirm_transaction(&transaction)?;
            logs.push(format!("交易成功! 签名: {}", signature));

            // 获取并打印合约日志
            std::thread::sleep(std::time::Duration::from_secs(1)); // 稍作等待以确保 RPC 节点已索引
            if let Ok(tx) = client.get_transaction(&signature, UiTransactionEncoding::Json) {
                if let Some(meta) = tx.transaction.meta {
                    if let OptionSerializer::Some(log_messages) = meta.log_messages {
                        for log in log_messages {
                            logs.push(format!("Log: {}", log));
                        }
                    }
                    if let Some(err) = meta.err {
                        return Err(anyhow::anyhow!("交易执行错误: {:?}", err));
                    }
                }
            }
            Ok(())
        };

        match run(&mut logs) {
            Ok(_) => (true, "铸造成功!".to_string(), logs),
            Err(e) => (false, format!("铸造失败: {:?}", e), logs),
        }
    }).await.unwrap();

    Json(ApiResponse { success: result.0, message: result.1, logs: result.2 })
}

// 转账处理函数
async fn transfer_handler(Json(req): Json<TransferRequest>) -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(move || -> (bool, String, Vec<String>) {
        let mut logs = Vec::new();
        let run = |logs: &mut Vec<String>| -> anyhow::Result<()> {
            let client = RpcClient::new(req.rpc_url);
            let program_id = Pubkey::from_str(&req.program_id)
                .map_err(|e| anyhow::anyhow!("无效的 Program ID: {}", e))?;
            let sender = read_keypair_file(&req.sender_keypair_path)
                .map_err(|e| anyhow::anyhow!("无法读取发送方 Keypair: {}", e))?;
            let receiver_pubkey = Pubkey::from_str(&req.receiver_address)
                .map_err(|e| anyhow::anyhow!("无效的接收方地址: {}", e))?;

            // 推导 PDA
            let (sender_pda, _) = Pubkey::find_program_address(
                &[&sender.pubkey().to_bytes()],
                &program_id,
            );
            let (receiver_pda, _) = Pubkey::find_program_address(
                &[&receiver_pubkey.to_bytes()],
                &program_id,
            );

            logs.push(format!("Sender: {}", sender.pubkey()));
            logs.push(format!("Sender PDA: {}", sender_pda));
            logs.push(format!("Receiver: {}", receiver_pubkey));
            logs.push(format!("Receiver PDA: {}", receiver_pda));
            logs.push(format!("Transfer Amount: {}", req.amount));

            // 构建指令数据: 0x01 + amount(u64 big endian)
            let mut data = vec![0x01];
            data.extend_from_slice(&req.amount.to_be_bytes());

            // 构建账户列表
            let accounts = vec![
                AccountMeta::new(sender.pubkey(), true), // Sender (Signer)
                AccountMeta::new(sender_pda, false),     // Sender PDA (Writable)
                AccountMeta::new_readonly(receiver_pubkey, false), // Receiver (Readonly, used for derivation)
                AccountMeta::new(receiver_pda, false),   // Receiver PDA (Writable)
                AccountMeta::new_readonly(system_program::id(), false),
                AccountMeta::new_readonly(sysvar::rent::ID, false),
            ];

            let instruction = Instruction::new_with_bytes(program_id, &data, accounts);
            let recent_blockhash = client.get_latest_blockhash()?;
            let transaction = Transaction::new_signed_with_payer(
                &[instruction],
                Some(&sender.pubkey()),
                &[&sender],
                recent_blockhash,
            );

            let signature = client.send_and_confirm_transaction(&transaction)?;
            logs.push(format!("交易成功! 签名: {}", signature));

            // 获取并打印合约日志
            std::thread::sleep(std::time::Duration::from_secs(1));
            if let Ok(tx) = client.get_transaction(&signature, UiTransactionEncoding::Json) {
                if let Some(meta) = tx.transaction.meta {
                    if let OptionSerializer::Some(log_messages) = meta.log_messages {
                        for log in log_messages {
                            logs.push(format!("Log: {}", log));
                        }
                    }
                    if let Some(err) = meta.err {
                        return Err(anyhow::anyhow!("交易执行错误: {:?}", err));
                    }
                }
            }
            Ok(())
        };

        match run(&mut logs) {
            Ok(_) => (true, "转账成功!".to_string(), logs),
            Err(e) => (false, format!("转账失败: {:?}", e), logs),
        }
    }).await.unwrap();

    Json(ApiResponse { success: result.0, message: result.1, logs: result.2 })
}

// 余额查询处理函数
async fn balance_handler(Json(req): Json<BalanceRequest>) -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(move || -> (bool, String, Vec<String>) {
        let mut logs = Vec::new();
        let run = |logs: &mut Vec<String>| -> anyhow::Result<u64> {
            let client = RpcClient::new(req.rpc_url);
            let program_id = Pubkey::from_str(&req.program_id)
                .map_err(|e| anyhow::anyhow!("无效的 Program ID: {}", e))?;
            let address = Pubkey::from_str(&req.address)
                .map_err(|e| anyhow::anyhow!("无效的钱包地址: {}", e))?;

            // 推导 PDA
            let (pda_pubkey, _) = Pubkey::find_program_address(
                &[&address.to_bytes()],
                &program_id,
            );

            logs.push(format!("查询钱包: {}", address));
            logs.push(format!("对应 PDA: {}", pda_pubkey));

            // 获取账户数据
            let account = client.get_account(&pda_pubkey)?;
            
            if account.data.len() < 8 {
                return Err(anyhow::anyhow!("账户数据长度不足 8 字节"));
            }

            // 解析数据 (Big Endian u64)
            let mut buf = [0u8; 8];
            buf.copy_from_slice(&account.data[0..8]);
            let balance = u64::from_be_bytes(buf);
            
            Ok(balance)
        };

        match run(&mut logs) {
            Ok(balance) => {
                logs.push(format!("💰 当前余额: {}", balance));
                (true, format!("查询成功! 余额: {}", balance), logs)
            },
            Err(e) => (false, format!("查询失败: {:?}", e), logs),
        }
    }).await.unwrap();

    Json(ApiResponse { success: result.0, message: result.1, logs: result.2 })
}
