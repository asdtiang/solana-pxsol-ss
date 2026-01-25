use solana_program::{self as sp, sysvar::Sysvar};
sp::entrypoint!(process_instruction);


pub fn process_instruction(
    program_id: &sp::pubkey::Pubkey,
    accounts: &[sp::account_info::AccountInfo],
    data: &[u8],
) -> sp::entrypoint::ProgramResult {
    // 将字节数组转为 &str
    match std::str::from_utf8(data) {
        Ok(v) => sp::msg!("写入数据: {}", v),
        Err(e) => sp::msg!("无效的 UTF-8 数据: {}", e),
    }

    let accounts_iter = &mut accounts.iter();
    // 获取用户账户（付款人/签名者）
    let account_user = sp::account_info::next_account_info(accounts_iter)?;
    // 获取数据账户（PDA，用于存储数据）
    let account_data = sp::account_info::next_account_info(accounts_iter)?;
    // 跳过后续账户（通常是 System Program）
    let _ = sp::account_info::next_account_info(accounts_iter)?;
    let _ = sp::account_info::next_account_info(accounts_iter)?;

    // 计算存储当前数据长度所需的最小免租金（Rent-Exempt）余额
    let rent_exemption = sp::rent::Rent::get()?.minimum_balance(data.len());

    // 1. 这里的种子必须和客户端 Pubkey::find_program_address 里的完全一致
    let seed_prefix = b"my_pda"; 
    // 计算预期的 PDA 地址和 bump 种子，用于后续签名或验证
    let (expected_pda, bump_seed) = sp::pubkey::Pubkey::find_program_address(
        &[seed_prefix, account_user.key.as_ref()], 
        program_id
    );

    // 如果数据账户的 Lamports 为 0，说明账户尚未创建
    if **account_data.try_borrow_lamports().unwrap() ==0 {
        // 使用 PDA 种子签名，通过 CPI 调用系统程序创建账户
        sp::program::invoke_signed(&sp::system_instruction::create_account(
            account_user.key, account_data.key, rent_exemption, data.len() as u64, program_id)
            , accounts, &[&[seed_prefix,&account_user.key.to_bytes(),&[bump_seed]]],)?;

        // 将数据写入新创建的账户
        account_data.data.borrow_mut().copy_from_slice(data);
        return Ok(());
    }

    // 如果现有余额不足以支付新的免租金要求（例如数据变长了），从用户账户转账补足
    if rent_exemption > account_data.lamports() {
        sp::program::invoke(&sp::system_instruction::transfer(account_user.key, account_data.key,
             rent_exemption - account_data.lamports()), accounts)?;
    }

    // 如果现有余额多于免租金要求（例如数据变短了），将多余金额退还给用户
    if rent_exemption < account_data.lamports() {
        **account_user.lamports.borrow_mut() = account_user.lamports() + account_data.lamports()  - rent_exemption;
        **account_data.lamports.borrow_mut() = rent_exemption;
    }

    // 调整账户数据大小并写入新数据
    account_data.resize(data.len());
    account_data.data.borrow_mut().copy_from_slice(data);

    Ok(())
}
