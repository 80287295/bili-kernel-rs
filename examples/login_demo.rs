//! 登录二维码流程演示。
//!
//! 运行方式：
//! ```bash
//! cargo run --example login_demo
//! ```
//!
//! 流程：
//! 1. 获取二维码（打印 url，用户用手机 B 站 App 扫码）
//! 2. 轮询扫码状态，直到确认
//! 3. 成功后打印 token 和 Cookie 字符串

use bili_kernel::core::BiliHttpClient;
use bili_kernel::services::AuthService;

#[tokio::main]
async fn main() {
    let client = BiliHttpClient::new();
    let auth = AuthService::new(client);

    println!("=== 获取登录二维码 ===");
    let qr = match auth.get_qr_code().await {
        Ok(qr) => qr,
        Err(e) => {
            eprintln!("获取二维码失败: {e}");
            return;
        }
    };

    println!("二维码 URL（请用手机 B 站 App 扫码）：");
    println!("{}", qr.url);
    println!();
    println!("（也可以用这个 URL 生成二维码图片）");
    println!("auth_code: {}", qr.auth_code);
    println!();
    println!("=== 等待扫码确认（最多 180 秒）===");

    match auth.wait_scan(&qr, 3, 60).await {
        Ok(token) => {
            println!();
            println!("✅ 登录成功！");
            println!("用户 mid: {}", token.mid);
            println!("access_token: {}", token.access_token);
            println!("refresh_token: {}", token.refresh_token);
            println!("expires_in: {} 秒", token.expires_in);
            println!();
            let cookie = token.to_cookie_string();
            println!("Cookie 字符串（用于下载等需要登录的功能）：");
            println!("{cookie}");
        }
        Err(e) => {
            eprintln!("登录失败: {e}");
        }
    }
}
