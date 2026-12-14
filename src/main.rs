mod app;
mod cli;
mod clipboard;
mod config;
mod editor;
mod i18n;
mod runner;
mod setup;
mod theme;
mod ui;
mod update;
mod workspace;

use anyhow::{Context, Result};
use app::{App, ExternalEditRequest};
use clap::Parser;
use cli::Commands;
use config::AppConfig;
use crossterm::event::{self, Event, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;
use theme::ThemeMode;

#[derive(Parser, Debug)]
#[command(
    name = "hurt",
    version,
    about = "基于 Rust 的高性能 Hurl TUI 工具（支持本地/全局作用域、分组管理、Postman 布局与自定义快捷键）"
)]
struct Cli {
    /// 指定本地工作目录（默认为当前目录）
    #[arg(short = 'd', long = "dir")]
    dir: Option<PathBuf>,

    /// 覆盖全局公共存储目录
    #[arg(short = 'g', long = "global-dir")]
    global_dir: Option<PathBuf>,

    /// 指定自定义配置文件路径（默认 ~/.config/hurt/config.toml）
    #[arg(short = 'c', long = "config")]
    config: Option<PathBuf>,

    /// 主题色卡：auto / github-light / flexoki-light / catppuccin-latte / tokyo-night / flexoki-dark / catppuccin-mocha
    #[arg(short = 't', long = "theme", value_parser = parse_theme_mode)]
    theme: Option<ThemeMode>,

    /// 仅打印当前配置路径与全局存储目录并退出
    #[arg(long = "show-paths")]
    show_paths: bool,

    /// 子命令模式（不传子命令则进入 TUI 交互界面）
    #[command(subcommand)]
    command: Option<Commands>,
}

fn parse_theme_mode(raw: &str) -> std::result::Result<ThemeMode, String> {
    ThemeMode::parse_str(raw).ok_or_else(|| {
        "主题仅支持 auto / light / dark / github-light / flexoki-light / catppuccin-latte / tokyo-night / flexoki-dark / catppuccin-mocha".to_string()
    })
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let config = AppConfig::load(cli.config.clone(), cli.global_dir.clone(), cli.theme)?;
    let local_root = match cli.dir {
        Some(dir) => dir.canonicalize().unwrap_or(dir),
        None => std::env::current_dir().context("获取当前目录失败")?,
    };

    if cli.show_paths {
        println!("配置文件: {}", config.config_path.display());
        println!("全局目录: {}", config.global_dir.display());
        println!("当前目录: {}", local_root.display());
        println!(
            "主题模式: {} (当前生效: {})",
            config.theme.label(),
            config.theme.resolve().label()
        );
        return Ok(());
    }

    if let Some(command) = cli.command {
        let exit_code = cli::execute_command(&config, &local_root, command)?;
        if exit_code != 0 {
            std::process::exit(exit_code);
        }
        return Ok(());
    }

    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = restore_terminal();
        original_hook(info);
    }));

    let mut terminal = setup_terminal()?;
    let mut app = App::new(config, local_root).with_overrides(cli.global_dir.clone(), cli.theme);

    let run_result = run_event_loop(&mut terminal, &mut app);
    let _ = restore_terminal();
    run_result
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<io::Stdout>>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;
    Ok(terminal)
}

fn restore_terminal() -> Result<()> {
    disable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, LeaveAlternateScreen)?;
    Ok(())
}

fn run_event_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> Result<()> {
    let mut needs_redraw = true;
    while !app.should_quit {
        if app.tick() {
            needs_redraw = true;
        }
        if needs_redraw {
            terminal.draw(|frame| ui::render(frame, app))?;
            needs_redraw = false;
        }

        if let Some(edit_req) = app.pending_external_edit.take() {
            open_in_external_editor(terminal, app, edit_req)?;
            needs_redraw = true;
            continue;
        }

        let poll_ms = if app.running_paths.is_empty() && app.toast.is_none() {
            150
        } else {
            60
        };
        if event::poll(Duration::from_millis(poll_ms))? {
            match event::read()? {
                Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                    app.handle_key(key_event);
                    needs_redraw = true;
                }
                Event::Resize(_, _) => {
                    needs_redraw = true;
                }
                _ => {}
            }
        }
    }
    Ok(())
}

fn open_in_external_editor(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
    req: ExternalEditRequest,
) -> Result<()> {
    let path = match &req {
        ExternalEditRequest::ApiFile(p) | ExternalEditRequest::ConfigFile(p) => p.clone(),
    };
    let editor_cmd = app.config.resolve_editor();

    restore_terminal()?;

    let mut parts = editor_cmd.split_whitespace();
    let program = parts.next().unwrap_or("vi");
    let args: Vec<&str> = parts.collect();

    let status = Command::new(program).args(&args).arg(&path).status();

    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen)?;
    terminal.clear()?;

    match status {
        Ok(s) if s.success() => app.reload_after_external_edit(req),
        Ok(s) => app.set_toast(
            format!("外部编辑器退出码: {:?}", s.code()),
            app::ToastKind::Info,
        ),
        Err(err) => app.set_toast(
            format!("无法启动编辑器 `{editor_cmd}`: {err}"),
            app::ToastKind::Error,
        ),
    }

    Ok(())
}
