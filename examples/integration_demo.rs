//! 集成演示：搜索（WBI 签名）+ 下载（BBDown）真实功能验证。
//!
//! 运行方式：
//! ```bash
//! cargo run --example integration_demo
//! ```

use bili_kernel::core::{BiliAuthenticator, BiliHttpClient};
use bili_kernel::models::search::SearchSortType;
use bili_kernel::services::{CodecPreference, DownloadConfig, DownloadService, SearchService};
use std::path::PathBuf;

#[tokio::main]
async fn main() {
    // === 搜索测试（WBI 签名实战）===
    println!("=== 测试搜索（WBI 签名）===");
    let client = BiliHttpClient::new();
    let auth = BiliAuthenticator::new();
    let mut search = SearchService::new(client.clone(), auth);

    match search
        .search_video("原神", 1, SearchSortType::Default)
        .await
    {
        Ok((videos, next)) => {
            println!("搜索成功！共 {} 条结果，下一页: {:?}", videos.len(), next);
            for v in videos.iter().take(3) {
                println!(
                    "  - {} (BV{}) 播放:{} UP:{}",
                    v.title, v.bvid, v.play, v.author
                );
            }
        }
        Err(e) => {
            eprintln!("搜索失败: {e}");
        }
    }

    // === 下载测试（仅下载音频，快速验证）===
    println!();
    println!("=== 测试下载（BBDown 仅音频）===");
    // 从环境变量读取 Cookie（B 站对未登录下载流做 403 拦截，需要登录态）
    // 用法：BILI_COOKIE="SESSDATA=xxx; bili_jct=yyy" cargo run --example integration_demo
    let cookie = std::env::var("BILI_COOKIE").ok().filter(|c| !c.is_empty());
    if cookie.is_none() {
        println!("[提示] 未设置 BILI_COOKIE 环境变量，下载将因 B 站 403 风控失败（未登录）。");
        println!("      这是 B 站对未登录下载的限制，非代码 bug。传入 Cookie 即可正常下载。");
    }

    let config = DownloadConfig {
        bbdown_path: "C:/Users/admin/BBDown/BBDown.exe".to_string(),
        ffmpeg_path: "C:/Users/admin/BBDown/ffmpeg/ffmpeg.exe".to_string(),
        work_dir: PathBuf::from("C:/Users/admin/Downloads/bili-test"),
        codec: CodecPreference::H264,
        cookie,
        access_token: None,
        use_app_api: true,
        download_danmaku: false,
    };
    let download = DownloadService::new(config);
    match download.download_audio_only("BV1GJ411x7h7").await {
        Ok(result) => {
            println!("下载命令退出码: {:?}", result.exit_code);
            println!("成功: {}", result.success);
            let lines: Vec<&str> = result.output.lines().take(15).collect();
            println!("输出前 15 行:\n{}", lines.join("\n"));
        }
        Err(e) => {
            eprintln!("下载失败: {e}");
        }
    }
}
