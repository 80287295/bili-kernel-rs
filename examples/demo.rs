//! 演示 bili-kernel-rs 的基本用法。
//!
//! 运行方式：
//! ```bash
//! cargo run --example demo -- <bvid>
//! ```

use bili_kernel::core::BiliHttpClient;
use bili_kernel::services::{UserService, VideoService};

#[tokio::main]
async fn main() {
    // 创建 HTTP 客户端（可选传入 Cookie 字符串）
    // 若要访问需要登录的接口，传入你的 Cookie：
    // let client = BiliHttpClient::with_cookies("SESSDATA=xxx; bili_jct=yyy");
    let client = BiliHttpClient::new();

    // 1. 演示视频信息查询
    let video_service = VideoService::new(client.clone());
    let bvid = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "BV1GJ411x7h7".to_string());

    println!("=== 查询视频信息: {bvid} ===");
    match video_service.get_video_info(&bvid).await {
        Ok(info) => {
            println!("标题: {}", info.title);
            println!("BV 号: {}", info.identifier.bvid);
            println!("aid: {}", info.identifier.aid);
            println!(
                "UP 主: {} (mid: {})",
                info.publisher_name, info.publisher_mid
            );
            println!("播放: {}", info.community.play);
            println!("点赞: {}", info.community.like);
            println!("投币: {}", info.community.coin);
            println!("收藏: {}", info.community.favorite);
            println!("简介: {}", info.description);
        }
        Err(e) => {
            eprintln!("获取视频信息失败: {e}");
        }
    }

    println!();

    // 2. 演示用户信息查询（未登录时返回未登录状态）
    println!("=== 查询当前用户信息 ===");
    let user_service = UserService::new(client.clone());
    match user_service.get_nav().await {
        Ok(nav) => {
            if nav.is_login {
                println!("已登录: {} (mid: {})", nav.uname, nav.mid);
                println!("头像: {}", nav.face);
                println!("签名: {}", nav.sign);
            } else {
                println!("未登录（nav 接口返回 is_login=false）");
            }
        }
        Err(e) => {
            eprintln!("获取用户信息失败: {e}");
        }
    }
}
