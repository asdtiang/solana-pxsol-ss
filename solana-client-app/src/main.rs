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
use solana_client::rpc_config::RpcTransactionConfig;
// 引入 Solana SDK 核心组件
use solana_sdk::{
    commitment_config::CommitmentConfig,
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    signature::{read_keypair_file, Signer},
    system_program, sysvar,
    transaction::Transaction,
};
use solana_transaction_status::{option_serializer::OptionSerializer, UiTransactionEncoding};
use std::net::SocketAddr;
use std::str::FromStr;

// 请求参数结构体
#[derive(Deserialize)]
struct WriteRequest {
    rpc_url: String,      // Solana RPC 节点 URL
    program_id: String,   // 目标智能合约的 Program ID
    keypair_path: String, // 本地 Keypair JSON 文件的路径
    data_input: String,   // 用户想要写入链上的字符串数据
}

#[derive(Deserialize)]
struct ReadRequest {
    rpc_url: String,      // Solana RPC 节点 URL
    program_id: String,   // 目标智能合约的 Program ID
    keypair_path: String, // 本地 Keypair JSON 文件的路径 (用于推导 PDA)
}

// 响应结构体
#[derive(Serialize)]
struct ApiResponse {
    success: bool,     // 操作是否成功
    message: String,   // 结果消息或错误描述
    logs: Vec<String>, // 执行过程中的日志记录
}

// 嵌入的 HTML 页面
const HTML_CONTENT: &str = r#"
<!DOCTYPE html>
<html lang="zh-CN">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Solana Web Client</title>
    <style>
        body { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif; max-width: 800px; margin: 0 auto; padding: 20px; background-color: #f9f9f9; }
        .container { background: white; padding: 30px; border-radius: 8px; box-shadow: 0 2px 10px rgba(0,0,0,0.1); }
        h1 { text-align: center; color: #333; }
        .form-group { margin-bottom: 15px; }
        label { display: block; margin-bottom: 5px; font-weight: 600; color: #555; }
        input[type="text"] { width: 100%; padding: 10px; border: 1px solid #ddd; border-radius: 4px; box-sizing: border-box; font-size: 14px; }
        select { width: 100%; padding: 10px; border: 1px solid #ddd; border-radius: 4px; box-sizing: border-box; font-size: 14px; background-color: white; }
        .btn-group { display: flex; gap: 10px; margin-top: 20px; }
        button { flex: 1; padding: 12px; cursor: pointer; background-color: #007bff; color: white; border: none; border-radius: 4px; font-size: 16px; transition: background 0.2s; }
        button:hover { background-color: #0056b3; }
        button:disabled { background-color: #ccc; cursor: not-allowed; }
        #logs { background: #1e1e1e; color: #d4d4d4; padding: 15px; border-radius: 4px; height: 300px; overflow-y: auto; white-space: pre-wrap; font-family: monospace; margin-top: 20px; font-size: 13px; }
        .log-entry { margin-bottom: 2px; }
    </style>
</head>
<body>
    <div class="container">
        <h1>Solana 链上数据读写 (Web版)</h1>
        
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
            <input type="text" id="program_id" value="4woqVWi1pV2tB5sM5y8upxVcz5qqYSVwbdEN5C4fUYuM">
        </div>
        <div class="form-group">
            <label>Keypair Path (服务端路径):</label>
            <input type="text" id="keypair_path" value="/home/asdtiang/.config/solana/id.json">
        </div>
        <div class="form-group">
            <label>存储数据:</label>
            <input type="text" id="data_input" value="我是好人，哈哈！">
        </div>

        <div class="btn-group">
            <button id="btnWrite" onclick="handleAction('write')">写入数据 (Write)</button>
            <button id="btnRead" onclick="handleAction('read')" style="background-color: #28a745;">读取数据 (Read)</button>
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
            const btnWrite = document.getElementById('btnWrite');
            const btnRead = document.getElementById('btnRead');
            btnWrite.disabled = true;
            btnRead.disabled = true;
            
            clearLog();
            appendLog(action === 'write' ? "🚀 开始写入数据..." : "🔍 开始读取数据...");

            const payload = {
                rpc_url: document.getElementById('rpc_url').value,
                program_id: document.getElementById('program_id').value,
                keypair_path: document.getElementById('keypair_path').value,
                data_input: document.getElementById('data_input').value
            };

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
                btnWrite.disabled = false;
                btnRead.disabled = false;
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
        .route("/api/write", post(write_handler))
        .route("/api/read", post(read_handler));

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

// 写入数据处理函数
async fn write_handler(Json(req): Json<WriteRequest>) -> impl IntoResponse {
    // 将阻塞的 Solana 操作放入 blocking task 中执行
    // 因为 solana-client 是同步的，直接在 async 函数中调用会阻塞 Tokio 运行时
    let result = tokio::task::spawn_blocking(move || -> (bool, String, Vec<String>) {
        let mut logs = Vec::new();
        
        let run = |logs: &mut Vec<String>| -> anyhow::Result<()> {
            // 1. 连接到 Solana RPC 节点
            let client = RpcClient::new(req.rpc_url);
            // 2. 解析 Program ID
            let program_id = Pubkey::from_str(&req.program_id)
                    .map_err(|e| anyhow::anyhow!("无效的 Program ID: {}", e))?;
                
            // 3. 读取本地钱包文件作为 Payer (支付交易费)
            let payer = read_keypair_file(&req.keypair_path)
                    .map_err(|e| anyhow::anyhow!("无法读取 Keypair 文件: {}", e))?;

            // 4. 计算 PDA (Program Derived Address)
            // 这里使用硬编码的种子 "my_pda" 和 payer 的公钥来推导地址
            let seed_str = "my_pda";
            let (pda_pubkey, _) = Pubkey::find_program_address(
                &[seed_str.as_bytes(), payer.pubkey().as_ref()],
                &program_id,
            );

            logs.push(format!("Payer: {}", payer.pubkey()));
            logs.push(format!("PDA: {}", pda_pubkey));

            // 5. 构建账户元数据列表 (AccountMeta)
            // 顺序必须与链上程序指令期望的顺序一致
            let accounts = vec![
                AccountMeta::new(payer.pubkey(), true),                 // Payer: 签名者，可写
                AccountMeta::new(pda_pubkey, false),                    // PDA: 存储数据的账户，可写 (由程序派生，不需要签名)
                AccountMeta::new_readonly(system_program::id(), false), // System Program: 用于创建账户
                AccountMeta::new_readonly(sysvar::rent::ID, false),     // Rent Sysvar: 用于租金计算
            ];

            // 6. 构建指令 (Instruction)
            let instruction = Instruction::new_with_bytes(
                program_id,
                req.data_input.as_bytes(),
                accounts,
            );

            // 7. 获取最新的区块哈希 (Blockhash)
            let recent_blockhash = client.get_latest_blockhash()?;
            
            // 8. 构建并签名交易
            let transaction = Transaction::new_signed_with_payer(
                &[instruction],
                Some(&payer.pubkey()),
                &[&payer as &dyn Signer],
                recent_blockhash,
            );

            // 9. 发送交易
            let signature = client.send_transaction(&transaction)?;
            logs.push(format!("交易已发送! 签名: {}", signature));
            logs.push("正在等待交易确认...".to_string());

            // 手动轮询确认状态
            let start = std::time::Instant::now();
            loop {
                if client.confirm_transaction(&signature)? {
                    break;
                }
                if start.elapsed().as_secs() > 60 {
                    return Err(anyhow::anyhow!("交易确认超时"));
                }
                std::thread::sleep(std::time::Duration::from_millis(1000));
            }
            
            logs.push("交易已确认!".to_string());

            // 10. 获取交易日志 (可选，用于调试)
            let config = RpcTransactionConfig {
                encoding: Some(UiTransactionEncoding::Json),
                commitment: Some(CommitmentConfig::confirmed()),
                max_supported_transaction_version: Some(0),
            };

            if let Ok(tx_details) = client.get_transaction_with_config(&signature, config) {
                if let Some(meta) = tx_details.transaction.meta {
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
            Ok(_) => (true, "写入成功!".to_string(), logs),
            Err(e) => (false, format!("写入失败: {:?}", e), logs),
        }
    }).await.unwrap();

    Json(ApiResponse {
        success: result.0,
        message: result.1,
        logs: result.2,
    })
}

// 读取数据处理函数
async fn read_handler(Json(req): Json<ReadRequest>) -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(move || -> (bool, String, Vec<String>) {
        let mut logs = Vec::new();
        
        let run = |logs: &mut Vec<String>| -> anyhow::Result<String> {
            // 1. 连接 RPC
            let client = RpcClient::new(req.rpc_url);
            let program_id = Pubkey::from_str(&req.program_id)
                    .map_err(|e| anyhow::anyhow!("无效的 Program ID: {}", e))?;
                
            // 2. 读取 Payer (这里主要为了获取公钥来推导 PDA)
            let payer = read_keypair_file(&req.keypair_path)
                    .map_err(|e| anyhow::anyhow!("无法读取 Keypair 文件: {}", e))?;

            // 3. 推导 PDA 地址
            let seed_str = "my_pda";
            let (pda_pubkey, _) = Pubkey::find_program_address(
                &[seed_str.as_bytes(), payer.pubkey().as_ref()],
                &program_id,
            );

            logs.push(format!("正在从 PDA 读取: {}", pda_pubkey));

            // 4. 获取账户信息
            let account = client.get_account(&pda_pubkey)?;
            // 5. 解析账户数据 (假设是 UTF-8 字符串)
            let data_str = String::from_utf8(account.data)
                    .map_err(|e| anyhow::anyhow!("无效的 UTF-8 数据: {}", e))?;
                
            Ok(data_str)
        };

        match run(&mut logs) {
            Ok(data) => {
                logs.push(format!("📄 链上数据内容: \n{}", data));
                (true, "读取成功!".to_string(), logs)
            },
            Err(e) => (false, format!("读取失败: {:?}", e), logs),
        }
    }).await.unwrap();

    Json(ApiResponse {
        success: result.0,
        message: result.1,
        logs: result.2,
    })
}