use crate::app::{App, FocusPane, Modal, ResponseTab, ToastKind, UpdateState, HTTP_METHODS};
use crate::config::Action;
use crate::i18n::{t, Language};
use crate::runner::{EntryRunResult, RunResult};
use crate::theme::{Theme, ThemePreset};
use crate::workspace::TreeNodeKind;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Borders, Clear, List, ListItem, Padding, Paragraph, Tabs, Wrap,
};
use ratatui::Frame;

const SPINNER_FRAMES: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

pub fn render(frame: &mut Frame, app: &mut App) {
    let theme = app.theme();
    let area = frame.area();

    // 整屏统一铺设当前主题的画布底色，保证 Dark / Light 在任意终端底色下都完整呈现且无色差断层
    frame.render_widget(
        Block::default().style(Style::default().bg(theme.canvas_bg).fg(theme.fg)),
        area,
    );

    let root_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(5),
            Constraint::Length(1),
        ])
        .split(area);

    render_top_bar(frame, app, &theme, root_chunks[0]);

    let main_area = root_chunks[1];
    if app.zoomed {
        match app.focus {
            FocusPane::Sidebar => render_sidebar(frame, app, &theme, main_area),
            FocusPane::Request => render_request_pane(frame, app, &theme, main_area),
            FocusPane::Response => render_response_pane(frame, app, &theme, main_area),
        }
    } else {
        let horiz = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(app.sidebar_percent),
                Constraint::Percentage(100 - app.sidebar_percent),
            ])
            .split(main_area);

        render_sidebar(frame, app, &theme, horiz[0]);

        let right_vert = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage(app.request_percent),
                Constraint::Percentage(100 - app.request_percent),
            ])
            .split(horiz[1]);

        render_request_pane(frame, app, &theme, right_vert[0]);
        render_response_pane(frame, app, &theme, right_vert[1]);
    }

    render_bottom_bar(frame, app, &theme, root_chunks[2]);

    if let Some(modal) = app.modal.clone() {
        render_modal(frame, app, &theme, &modal, area);
    }
}

fn render_top_bar(frame: &mut Frame, app: &App, theme: &Theme, area: Rect) {
    let lang = app.language;
    let cwd_display = shorten_path(&app.local_root.to_string_lossy(), 42);
    let env_display = app
        .selected_env
        .as_ref()
        .map(|e| e.label.as_str())
        .unwrap_or(t(lang, "无", "None"));

    let mut spans = vec![
        Span::styled(
            " hurt",
            Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
        ),
        Span::styled("  ·  ", Style::default().fg(theme.fg_subtle)),
        Span::styled(cwd_display, Style::default().fg(theme.fg_muted)),
        Span::styled(
            t(lang, "  ·  视图 ", "  ·  Scope "),
            Style::default().fg(theme.fg_subtle),
        ),
        Span::styled(
            app.scope_filter.label_in(lang),
            Style::default().fg(theme.fg),
        ),
        Span::styled(
            t(lang, "  ·  环境 ", "  ·  Env "),
            Style::default().fg(theme.fg_subtle),
        ),
        Span::styled(env_display, Style::default().fg(theme.fg)),
        Span::styled(
            t(lang, "  ·  主题 ", "  ·  Theme "),
            Style::default().fg(theme.fg_subtle),
        ),
        Span::styled(
            app.resolved_theme.label(),
            Style::default().fg(theme.fg_muted),
        ),
    ];

    if let Some(notice) = &app.update_notice {
        spans.push(Span::styled(
            t(lang, "  ·  ⬆ 新版本 ", "  ·  ⬆ Update "),
            Style::default().fg(theme.warning),
        ));
        spans.push(Span::styled(
            format!("v{}", notice.latest),
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD),
        ));
    }

    if app.zoomed {
        spans.push(Span::styled(
            t(lang, "  ·  全屏", "  ·  Zoom"),
            Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
        ));
    }

    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::default().bg(theme.canvas_bg).fg(theme.fg)),
        area,
    );
}

fn render_sidebar(frame: &mut Frame, app: &mut App, theme: &Theme, area: Rect) {
    let lang = app.language;
    let focused = app.focus == FocusPane::Sidebar && app.inline_editor.is_none();
    let border_style = if focused {
        Style::default().fg(theme.border_focused)
    } else {
        Style::default().fg(theme.border_unfocused)
    };
    let title_style = if focused {
        Style::default().fg(theme.fg).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.fg_muted)
    };

    let title = if app.search_active {
        format!(
            " {} [{}: {}█] ",
            t(lang, "API 列表", "APIs"),
            t(lang, "搜索", "Search"),
            app.search_query
        )
    } else if !app.search_query.is_empty() {
        format!(
            " {} [{}: {} · Esc] ",
            t(lang, "API 列表", "APIs"),
            t(lang, "筛选", "Filter"),
            app.search_query
        )
    } else {
        format!(
            " {} ({}) ",
            t(lang, "API 列表", "APIs"),
            app.scope_filter.label_in(lang)
        )
    };

    let pad = if app.density.extra_padding() {
        Padding::new(1, 1, 1, 0)
    } else {
        Padding::ZERO
    };

    let block = Block::default()
        .title(Span::styled(title, title_style))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(border_style)
        .padding(pad)
        .style(Style::default().bg(theme.canvas_bg).fg(theme.fg));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let visible_height = inner.height as usize;
    if visible_height == 0 {
        return;
    }

    if app.selected_idx < app.sidebar_scroll {
        app.sidebar_scroll = app.selected_idx;
    } else if app.selected_idx >= app.sidebar_scroll + visible_height {
        app.sidebar_scroll = app.selected_idx + 1 - visible_height;
    }

    let spinner = SPINNER_FRAMES[app.spinner_tick % SPINNER_FRAMES.len()];
    let items: Vec<ListItem> = app
        .nodes
        .iter()
        .enumerate()
        .skip(app.sidebar_scroll)
        .take(visible_height)
        .map(|(idx, node)| {
            let is_selected = idx == app.selected_idx;
            let indicator = if is_selected && focused { "▎" } else { " " };
            let indent = "  ".repeat(node.depth);
            let mut spans = vec![
                Span::styled(
                    indicator,
                    Style::default().fg(if focused { theme.fg } else { theme.fg_subtle }),
                ),
                Span::raw(indent),
            ];

            match &node.kind {
                TreeNodeKind::ScopeHeader => {
                    let icon = if app.collapsed_dirs.contains(&node.path) {
                        "▸"
                    } else {
                        "▾"
                    };
                    spans.push(Span::styled(
                        format!("{icon} {} ", node.scope.title_in(lang)),
                        Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
                    ));
                    spans.push(Span::styled(
                        format!("{}", node.api_count),
                        Style::default().fg(theme.fg_subtle),
                    ));
                }
                TreeNodeKind::Group => {
                    let icon = if app.collapsed_dirs.contains(&node.path) {
                        "▸"
                    } else {
                        "▾"
                    };
                    spans.push(Span::styled(
                        format!("{icon} {}/ ", node.name),
                        Style::default().fg(theme.fg_muted),
                    ));
                    spans.push(Span::styled(
                        format!("{}", node.api_count),
                        Style::default().fg(theme.fg_subtle),
                    ));
                }
                TreeNodeKind::Api { method, .. } => {
                    let status_span = if app.running_paths.contains(&node.path) {
                        Span::styled(format!("{spinner} "), Style::default().fg(theme.warning))
                    } else if let Some(res) = app.results.get(&node.path) {
                        if res.success {
                            Span::styled("● ", Style::default().fg(theme.success))
                        } else {
                            Span::styled("● ", Style::default().fg(theme.danger))
                        }
                    } else {
                        Span::styled("· ", Style::default().fg(theme.fg_subtle))
                    };
                    spans.push(status_span);
                    spans.push(Span::styled(
                        format!("{:<4} ", short_method(method)),
                        Style::default().fg(theme.fg_muted),
                    ));
                    spans.push(Span::styled(
                        node.name.clone(),
                        Style::default().fg(theme.fg),
                    ));
                }
            }

            let style = if is_selected {
                Style::default()
                    .bg(if focused {
                        theme.select_bg_focused
                    } else {
                        theme.select_bg_unfocused
                    })
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().bg(theme.canvas_bg)
            };
            ListItem::new(Line::from(spans)).style(style)
        })
        .collect();

    frame.render_widget(
        List::new(items).style(Style::default().bg(theme.canvas_bg)),
        inner,
    );
}

fn render_request_pane(frame: &mut Frame, app: &mut App, theme: &Theme, area: Rect) {
    let lang = app.language;
    let editing = app.inline_editor.is_some();
    let focused = app.focus == FocusPane::Request || editing;
    let border_style = if editing {
        Style::default().fg(theme.border_editing)
    } else if focused {
        Style::default().fg(theme.border_focused)
    } else {
        Style::default().fg(theme.border_unfocused)
    };
    let title_style = if editing {
        Style::default()
            .fg(theme.border_editing)
            .add_modifier(Modifier::BOLD)
    } else if focused {
        Style::default().fg(theme.fg).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.fg_muted)
    };

    let title = if let Some(editor) = &app.inline_editor {
        let dirty = if editor.dirty {
            t(lang, " *未保存", " *modified")
        } else {
            t(lang, " 已保存", " saved")
        };
        format!(
            " {}{dirty} [{}] ",
            t(lang, "请求编辑", "Edit Request"),
            t(
                lang,
                "Ctrl+S保存 · Ctrl+R保存并执行 · Esc退出",
                "Ctrl+S Save · Ctrl+R Save & Run · Esc Exit"
            )
        )
    } else {
        t(lang, " 请求详情（Hurl） ", " Request (Hurl) ").to_string()
    };

    let pad = if app.density.extra_padding() {
        Padding::new(1, 1, 0, 0)
    } else {
        Padding::ZERO
    };

    let block = Block::default()
        .title(Span::styled(title, title_style))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(border_style)
        .padding(pad)
        .style(Style::default().bg(theme.canvas_bg).fg(theme.fg));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 2 {
        return;
    }

    let Some(api_path) = app.current_api_path.clone() else {
        let hint = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                t(
                    lang,
                    "  请在左侧选择一个 .hurl API，或按 n 新建一个 API",
                    "  Select a .hurl API on the left, or press n to create one",
                ),
                Style::default().fg(theme.fg_muted),
            )),
            Line::from(Span::styled(
                t(
                    lang,
                    "  全局存储目录已默认挂载，在任意目录下启动 hurt 都能直接访问",
                    "  Global store is always mounted and accessible from any directory",
                ),
                Style::default().fg(theme.fg_subtle),
            )),
        ]);
        frame.render_widget(hint, inner);
        return;
    };

    let show_div = app.density.show_dividers();
    let constraints = if show_div {
        vec![
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
        ]
    } else {
        vec![Constraint::Length(1), Constraint::Min(1)]
    };
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(inner);

    let path_label =
        display_relative_path(&api_path, &app.local_root, &app.config.global_dir, lang);
    let header_line = Line::from(vec![
        Span::styled(
            format!(" {} ", app.current_api_method),
            Style::default()
                .fg(theme.method_color(&app.current_api_method))
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            if app.current_api_url.is_empty() {
                t(lang, "(未检测到 URL)", "(No URL detected)").to_string()
            } else {
                app.current_api_url.clone()
            },
            Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("  ·  {path_label}"),
            Style::default().fg(theme.fg_subtle),
        ),
    ]);
    frame.render_widget(Paragraph::new(header_line), chunks[0]);
    let body_area = if show_div {
        render_divider(frame, theme, chunks[1]);
        chunks[2]
    } else {
        chunks[1]
    };
    if let Some(editor) = app.inline_editor.as_mut() {
        editor.ensure_cursor_visible(body_area.height as usize);
        let visible_lines: Vec<Line> = editor
            .lines
            .iter()
            .enumerate()
            .skip(editor.scroll_row)
            .take(body_area.height as usize)
            .map(|(line_idx, text)| {
                let mut spans = vec![Span::styled(
                    format!("{:>3} │ ", line_idx + 1),
                    Style::default().fg(theme.fg_subtle),
                )];
                spans.extend(highlight_hurl_line(text, theme));
                Line::from(spans)
            })
            .collect();
        frame.render_widget(Paragraph::new(visible_lines), body_area);

        let cursor_y = body_area.y + (editor.cursor_row.saturating_sub(editor.scroll_row)) as u16;
        let prefix_cols = 6u16;
        let visual_col: usize = editor.lines[editor.cursor_row]
            .chars()
            .take(editor.cursor_col)
            .map(char_display_width)
            .sum();
        let cursor_x = (body_area.x + prefix_cols + visual_col as u16)
            .min(body_area.x + body_area.width.saturating_sub(1));
        if cursor_y < body_area.y + body_area.height {
            frame.set_cursor_position((cursor_x, cursor_y));
        }
    } else {
        let lines: Vec<Line> = app
            .current_api_content
            .lines()
            .enumerate()
            .map(|(idx, text)| {
                let mut spans = vec![Span::styled(
                    format!("{:>3} │ ", idx + 1),
                    Style::default().fg(theme.fg_subtle),
                )];
                spans.extend(highlight_hurl_line(text, theme));
                Line::from(spans)
            })
            .collect();
        frame.render_widget(
            Paragraph::new(lines).scroll((app.request_scroll, 0)),
            body_area,
        );
    }
}

fn render_response_pane(frame: &mut Frame, app: &App, theme: &Theme, area: Rect) {
    let lang = app.language;
    let focused = app.focus == FocusPane::Response && app.inline_editor.is_none();
    let border_style = if focused {
        Style::default().fg(theme.border_focused)
    } else {
        Style::default().fg(theme.border_unfocused)
    };
    let title_style = if focused {
        Style::default().fg(theme.fg).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.fg_muted)
    };

    let pad = if app.density.extra_padding() {
        Padding::new(1, 1, 0, 0)
    } else {
        Padding::ZERO
    };

    let block = Block::default()
        .title(Span::styled(
            t(lang, " 响应详情 ", " Response "),
            title_style,
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(border_style)
        .padding(pad)
        .style(Style::default().bg(theme.canvas_bg).fg(theme.fg));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 3 {
        return;
    }

    let show_div = app.density.show_dividers();
    let constraints = if show_div {
        vec![
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
        ]
    } else {
        vec![
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
        ]
    };
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(inner);

    if app.is_current_running() {
        let spinner = SPINNER_FRAMES[app.spinner_tick % SPINNER_FRAMES.len()];
        let line = Line::from(vec![Span::styled(
            format!(
                " {spinner} {}",
                t(lang, "正在执行 hurl 请求，请稍候…", "Running hurl request…")
            ),
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD),
        )]);
        frame.render_widget(Paragraph::new(line), chunks[0]);
        return;
    }

    let Some(result) = app.current_result() else {
        let hint = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                if lang.is_en() {
                    format!(
                        "  Press {} to run, or {} to open HTML report in browser",
                        app.config.keymap.primary_key(Action::Run),
                        app.config.keymap.primary_key(Action::OpenHtmlReport),
                    )
                } else {
                    format!(
                        "  按 {} 执行当前 API，按 {} 生成浏览器 HTML 验收报告",
                        app.config.keymap.primary_key(Action::Run),
                        app.config.keymap.primary_key(Action::OpenHtmlReport),
                    )
                },
                Style::default().fg(theme.fg_muted),
            )),
        ]);
        frame.render_widget(hint, inner);
        return;
    };

    let entry_idx = app
        .response_entry_idx
        .min(result.entries.len().saturating_sub(1));
    let entry = result.entries.get(entry_idx);

    render_response_status_bar(frame, theme, lang, result, entry, entry_idx, chunks[0]);
    render_response_tabs(frame, theme, app.response_tab, entry, chunks[1]);
    let content_area = if show_div {
        render_divider(frame, theme, chunks[2]);
        chunks[3]
    } else {
        chunks[2]
    };

    let content_lines = match app.response_tab {
        ResponseTab::Body => build_body_lines(theme, lang, result, entry),
        ResponseTab::Headers => build_headers_lines(theme, lang, entry),
        ResponseTab::Asserts => build_asserts_lines(theme, lang, result, entry),
        ResponseTab::Raw => build_raw_lines(theme, lang, result),
    };

    frame.render_widget(
        Paragraph::new(content_lines)
            .wrap(Wrap { trim: false })
            .scroll((app.response_scroll, 0)),
        content_area,
    );
}

fn render_response_status_bar(
    frame: &mut Frame,
    theme: &Theme,
    lang: Language,
    result: &RunResult,
    entry: Option<&EntryRunResult>,
    entry_idx: usize,
    area: Rect,
) {
    let mut spans = Vec::new();

    if let Some(status) = entry.and_then(|e| e.status) {
        let color = match status {
            200..=299 => theme.success,
            300..=399 => theme.accent,
            400..=499 => theme.warning,
            _ => theme.danger,
        };
        spans.push(Span::styled(
            format!(" ● HTTP {status}"),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ));
    } else if result.success {
        spans.push(Span::styled(
            " ● OK",
            Style::default()
                .fg(theme.success)
                .add_modifier(Modifier::BOLD),
        ));
    } else {
        spans.push(Span::styled(
            " ● ERR",
            Style::default()
                .fg(theme.danger)
                .add_modifier(Modifier::BOLD),
        ));
    }

    let duration = entry
        .map(|e| format!("{:.1}ms", e.duration_ms))
        .unwrap_or_else(|| format!("{}ms", result.total_time_ms));
    let bytes = entry
        .map(|e| format_bytes(e.response_bytes))
        .unwrap_or_else(|| "0 B".to_string());

    spans.push(Span::styled("  ·  ", Style::default().fg(theme.fg_subtle)));
    spans.push(Span::styled(duration, Style::default().fg(theme.fg)));
    spans.push(Span::styled("  ·  ", Style::default().fg(theme.fg_subtle)));
    spans.push(Span::styled(bytes, Style::default().fg(theme.fg)));
    spans.push(Span::styled("  ·  ", Style::default().fg(theme.fg_subtle)));
    spans.push(Span::styled(
        &result.executed_at,
        Style::default().fg(theme.fg_muted),
    ));

    if result.entries.len() > 1 {
        spans.push(Span::styled(
            format!(
                "  ·  {} {}/{} (< / >)",
                t(lang, "步骤", "Step"),
                entry_idx + 1,
                result.entries.len()
            ),
            Style::default().fg(theme.fg_muted),
        ));
    }

    if let Some(err) = &result.error_summary {
        spans.push(Span::styled(
            format!("  ·  {err}"),
            Style::default().fg(theme.danger),
        ));
    }

    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn render_response_tabs(
    frame: &mut Frame,
    theme: &Theme,
    active: ResponseTab,
    entry: Option<&EntryRunResult>,
    area: Rect,
) {
    let header_count = entry.map(|e| e.response_headers.len()).unwrap_or(0);
    let assert_count = entry.map(|e| e.asserts.len()).unwrap_or(0);
    let pass_count = entry
        .map(|e| e.asserts.iter().filter(|a| a.success).count())
        .unwrap_or(0);

    let titles = vec![
        Line::from("1:Body"),
        Line::from(format!("2:Headers({header_count})")),
        Line::from(format!("3:Asserts({pass_count}/{assert_count})")),
        Line::from("4:Raw"),
    ];

    let tabs = Tabs::new(titles)
        .select(active.index())
        .style(Style::default().fg(theme.fg_subtle))
        .highlight_style(
            Style::default()
                .fg(theme.fg)
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
        )
        .divider("  ");
    frame.render_widget(tabs, area);
}

fn build_body_lines(
    theme: &Theme,
    lang: Language,
    result: &RunResult,
    entry: Option<&EntryRunResult>,
) -> Vec<Line<'static>> {
    let Some(entry) = entry else {
        return build_raw_lines(theme, lang, result);
    };
    if entry.response_body_pretty.is_empty() {
        return vec![Line::from(Span::styled(
            t(lang, "  (空响应体)", "  (Empty body)"),
            Style::default().fg(theme.fg_subtle),
        ))];
    }
    if entry.is_json {
        entry
            .response_body_pretty
            .lines()
            .map(|l| highlight_json_line(l, theme))
            .collect()
    } else {
        entry
            .response_body_pretty
            .lines()
            .map(|l| Line::from(Span::styled(l.to_string(), Style::default().fg(theme.fg))))
            .collect()
    }
}

fn build_headers_lines(
    theme: &Theme,
    lang: Language,
    entry: Option<&EntryRunResult>,
) -> Vec<Line<'static>> {
    let Some(entry) = entry else {
        return vec![Line::from(Span::styled(
            t(lang, "  (无请求头/响应头数据)", "  (No header data)"),
            Style::default().fg(theme.fg_subtle),
        ))];
    };
    let mut lines = Vec::new();
    lines.push(Line::from(Span::styled(
        format!(
            " {} ({} {})",
            t(lang, "响应头", "Response Headers"),
            entry.http_version,
            entry.status.map(|s| s.to_string()).unwrap_or_default()
        ),
        Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
    )));
    for h in &entry.response_headers {
        lines.push(Line::from(vec![
            Span::styled(
                format!("  {}: ", h.name),
                Style::default().fg(theme.fg_muted),
            ),
            Span::styled(h.value.clone(), Style::default().fg(theme.fg)),
        ]));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        format!(
            " {} ({} {})",
            t(lang, "请求头", "Request Headers"),
            entry.method,
            entry.url
        ),
        Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
    )));
    for h in &entry.request_headers {
        lines.push(Line::from(vec![
            Span::styled(
                format!("  {}: ", h.name),
                Style::default().fg(theme.fg_muted),
            ),
            Span::styled(h.value.clone(), Style::default().fg(theme.fg)),
        ]));
    }

    if !entry.query_params.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            t(lang, " Query 参数", " Query Params"),
            Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
        )));
        for q in &entry.query_params {
            lines.push(Line::from(vec![
                Span::styled(
                    format!("  {} = ", q.name),
                    Style::default().fg(theme.fg_muted),
                ),
                Span::styled(q.value.clone(), Style::default().fg(theme.fg)),
            ]));
        }
    }

    if !entry.curl_cmd.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            t(
                lang,
                " 等价 cURL（按 C 复制）",
                " Equivalent cURL (press C to copy)",
            ),
            Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(Span::styled(
            format!("  {}", entry.curl_cmd),
            Style::default().fg(theme.fg_muted),
        )));
    }

    lines
}

fn build_asserts_lines(
    theme: &Theme,
    lang: Language,
    result: &RunResult,
    entry: Option<&EntryRunResult>,
) -> Vec<Line<'static>> {
    let Some(entry) = entry else {
        return build_raw_lines(theme, lang, result);
    };
    let mut lines = Vec::new();

    lines.push(Line::from(Span::styled(
        t(lang, " 断言结果 [Asserts]", " Assertions [Asserts]"),
        Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
    )));
    if entry.asserts.is_empty() {
        lines.push(Line::from(Span::styled(
            t(lang, "  (未配置断言)", "  (No assertions configured)"),
            Style::default().fg(theme.fg_subtle),
        )));
    } else {
        for a in &entry.asserts {
            let (badge, color) = if a.success {
                ("PASS", theme.success)
            } else {
                ("FAIL", theme.danger)
            };
            let msg = a.message.clone().unwrap_or_default();
            lines.push(Line::from(vec![
                Span::styled(
                    format!("  [{badge}] "),
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    if lang.is_en() {
                        format!("line {} ", a.line)
                    } else {
                        format!("第 {} 行 ", a.line)
                    },
                    Style::default().fg(theme.fg_muted),
                ),
                Span::styled(msg, Style::default().fg(theme.fg)),
            ]));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        t(lang, " 捕获变量 [Captures]", " Captures [Captures]"),
        Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
    )));
    if entry.captures.is_empty() {
        lines.push(Line::from(Span::styled(
            t(lang, "  (无捕获变量)", "  (No captures)"),
            Style::default().fg(theme.fg_subtle),
        )));
    } else {
        for cap in &entry.captures {
            lines.push(Line::from(vec![
                Span::styled(
                    format!("  {} = ", cap.name),
                    Style::default().fg(theme.fg_muted),
                ),
                Span::styled(cap.value.clone(), Style::default().fg(theme.fg)),
            ]));
        }
    }

    if !result.success {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            t(lang, " 错误详情", " Errors"),
            Style::default()
                .fg(theme.danger)
                .add_modifier(Modifier::BOLD),
        )));
        for line in result.raw_stderr.lines().filter(|l| !l.starts_with('*')) {
            lines.push(Line::from(Span::styled(
                format!("  {line}"),
                Style::default().fg(theme.danger),
            )));
        }
    }

    lines
}

fn build_raw_lines(theme: &Theme, lang: Language, result: &RunResult) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    if !result.raw_stderr.is_empty() {
        for line in result.raw_stderr.lines() {
            let color = if line.trim_start().starts_with("error:") {
                theme.danger
            } else if line.starts_with("* ") {
                theme.fg_subtle
            } else if line.starts_with("> ") {
                theme.fg_muted
            } else if line.starts_with("< ") {
                theme.success
            } else {
                theme.fg_muted
            };
            lines.push(Line::from(Span::styled(
                line.to_string(),
                Style::default().fg(color),
            )));
        }
    }
    if !result.raw_stdout.is_empty() {
        lines.push(Line::from(Span::styled(
            "── STDOUT ──",
            Style::default().fg(theme.accent),
        )));
        for line in result.raw_stdout.lines() {
            lines.push(Line::from(Span::styled(
                line.to_string(),
                Style::default().fg(theme.fg),
            )));
        }
    }
    if lines.is_empty() {
        lines.push(Line::from(Span::styled(
            t(lang, "  (无原始日志输出)", "  (No raw output)"),
            Style::default().fg(theme.fg_subtle),
        )));
    }
    lines
}

fn render_bottom_bar(frame: &mut Frame, app: &App, theme: &Theme, area: Rect) {
    let lang = app.language;
    if let Some(toast) = &app.toast {
        let dot_color = match toast.kind {
            ToastKind::Info => theme.fg_muted,
            ToastKind::Success => theme.success,
            ToastKind::Error => theme.danger,
        };
        let line = Line::from(vec![
            Span::styled(" ● ", Style::default().fg(dot_color)),
            Span::styled(toast.message.clone(), Style::default().fg(theme.fg)),
        ]);
        frame.render_widget(
            Paragraph::new(line).style(Style::default().bg(theme.canvas_bg)),
            area,
        );
        return;
    }

    let km = &app.config.keymap;
    let mut spans = vec![Span::raw(" ")];
    if app.inline_editor.is_some() {
        push_key_hint(&mut spans, "Ctrl+S", t(lang, "保存", "Save"), theme);
        push_key_hint(
            &mut spans,
            "Ctrl+R",
            t(lang, "保存并执行", "Save & Run"),
            theme,
        );
        push_key_hint(&mut spans, "Esc", t(lang, "退出编辑", "Exit"), theme);
    } else if app.search_active {
        push_key_hint(
            &mut spans,
            t(lang, "输入", "Type"),
            t(lang, "实时筛选", "Filter"),
            theme,
        );
        push_key_hint(&mut spans, "Enter", t(lang, "确认", "Confirm"), theme);
        push_key_hint(&mut spans, "Esc", t(lang, "清空并退出", "Clear"), theme);
    } else {
        let pairs = [
            (km.primary_key(Action::Run), t(lang, "执行", "Run")),
            (km.primary_key(Action::EditInline), t(lang, "编辑", "Edit")),
            (km.primary_key(Action::NewApi), t(lang, "新建", "New")),
            (km.primary_key(Action::NewGroup), t(lang, "分组", "Group")),
            (km.primary_key(Action::Delete), t(lang, "删除", "Del")),
            (km.primary_key(Action::SelectEnv), t(lang, "环境", "Env")),
            (
                km.primary_key(Action::OpenHtmlReport),
                t(lang, "报告", "HTML"),
            ),
            (km.primary_key(Action::Refresh), t(lang, "刷新", "Refresh")),
            (
                km.primary_key(Action::ToggleTheme),
                t(lang, "主题", "Theme"),
            ),
            (
                km.primary_key(Action::OpenSettings),
                t(lang, "设置", "Settings"),
            ),
            (km.primary_key(Action::Help), t(lang, "帮助", "Help")),
            (km.primary_key(Action::Quit), t(lang, "退出", "Quit")),
        ];
        for (key, desc) in pairs {
            push_key_hint(&mut spans, &key, desc, theme);
        }
    }

    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::default().bg(theme.canvas_bg).fg(theme.fg)),
        area,
    );
}

fn push_key_hint(spans: &mut Vec<Span<'static>>, key: &str, desc: &str, theme: &Theme) {
    spans.push(Span::styled(
        key.to_string(),
        Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
    ));
    spans.push(Span::styled(
        format!(" {desc}   "),
        Style::default().fg(theme.fg_muted),
    ));
}

fn render_divider(frame: &mut Frame, theme: &Theme, area: Rect) {
    let line = "─".repeat(area.width as usize);
    frame.render_widget(
        Paragraph::new(Span::styled(line, Style::default().fg(theme.separator))),
        area,
    );
}

fn render_modal(frame: &mut Frame, app: &App, theme: &Theme, modal: &Modal, area: Rect) {
    let lang = app.language;
    match modal {
        Modal::NewApi {
            target_dir,
            target_scope,
            name,
            method_idx,
            url,
            active_field,
        } => {
            let popup = centered_rect(62, 13, area);
            frame.render_widget(Clear, popup);
            let block = Block::default()
                .title(Span::styled(
                    " 新建 API (.hurl) ",
                    Style::default()
                        .fg(theme.accent)
                        .add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border_focused))
                .style(Style::default().bg(theme.modal_bg).fg(theme.fg));
            let inner = block.inner(popup);
            frame.render_widget(block, popup);

            let field_style = |idx: usize| {
                if *active_field == idx {
                    Style::default()
                        .fg(theme.accent_fg)
                        .bg(theme.accent)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(theme.fg)
                }
            };

            let method_spans: Vec<Span> = HTTP_METHODS
                .iter()
                .enumerate()
                .flat_map(|(i, m)| {
                    let style = if i == *method_idx {
                        Style::default()
                            .fg(theme.accent_fg)
                            .bg(theme.accent)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(theme.fg_subtle)
                    };
                    vec![Span::styled(format!(" {m} "), style), Span::raw(" ")]
                })
                .collect();

            let mut method_line = vec![Span::styled(
                " 方法: ",
                if *active_field == 1 {
                    Style::default()
                        .fg(theme.accent)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(theme.fg_muted)
                },
            )];
            method_line.extend(method_spans);

            let lines = vec![
                Line::from(Span::styled(
                    format!(
                        " 目标位置: [{}] {}",
                        target_scope.title(),
                        shorten_path(&target_dir.to_string_lossy(), 44)
                    ),
                    Style::default().fg(theme.fg_subtle),
                )),
                Line::from(""),
                Line::from(vec![
                    Span::styled(" 名称: ", Style::default().fg(theme.fg_muted)),
                    Span::styled(
                        format!(" {name}{} ", if *active_field == 0 { "█" } else { "" }),
                        field_style(0),
                    ),
                ]),
                Line::from(""),
                Line::from(method_line),
                Line::from(""),
                Line::from(vec![
                    Span::styled(" URL:  ", Style::default().fg(theme.fg_muted)),
                    Span::styled(
                        format!(" {url}{} ", if *active_field == 2 { "█" } else { "" }),
                        field_style(2),
                    ),
                ]),
                Line::from(""),
                Line::from(Span::styled(
                    " Tab/↑↓ 切项 │ ←→ 选方法 │ Enter 创建 │ Esc 取消",
                    Style::default().fg(theme.fg_subtle),
                )),
            ];
            frame.render_widget(
                Paragraph::new(lines).style(Style::default().bg(theme.modal_bg)),
                inner,
            );
        }
        Modal::NewGroup {
            parent_dir,
            parent_scope,
            name,
        } => {
            let popup = centered_rect(56, 8, area);
            frame.render_widget(Clear, popup);
            let block = Block::default()
                .title(Span::styled(
                    " 新建分组目录 ",
                    Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border_focused))
                .style(Style::default().bg(theme.modal_bg).fg(theme.fg));
            let inner = block.inner(popup);
            frame.render_widget(block, popup);

            let lines = vec![
                Line::from(Span::styled(
                    format!(
                        " 父目录: [{}] {}",
                        parent_scope.title(),
                        shorten_path(&parent_dir.to_string_lossy(), 40)
                    ),
                    Style::default().fg(theme.fg_subtle),
                )),
                Line::from(""),
                Line::from(vec![
                    Span::styled(" 分组名: ", Style::default().fg(theme.fg_muted)),
                    Span::styled(
                        format!(" {name}█ "),
                        Style::default()
                            .fg(theme.accent_fg)
                            .bg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                ]),
                Line::from(""),
                Line::from(Span::styled(
                    " Enter 创建 │ Esc 取消",
                    Style::default().fg(theme.fg_subtle),
                )),
            ];
            frame.render_widget(
                Paragraph::new(lines).style(Style::default().bg(theme.modal_bg)),
                inner,
            );
        }
        Modal::Rename { name, is_api, .. } => {
            let popup = centered_rect(54, 7, area);
            frame.render_widget(Clear, popup);
            let title = if *is_api {
                " 重命名 API "
            } else {
                " 重命名分组 "
            };
            let block = Block::default()
                .title(Span::styled(
                    title,
                    Style::default()
                        .fg(theme.accent)
                        .add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border_focused))
                .style(Style::default().bg(theme.modal_bg).fg(theme.fg));
            let inner = block.inner(popup);
            frame.render_widget(block, popup);

            let lines = vec![
                Line::from(""),
                Line::from(vec![
                    Span::styled(" 新名称: ", Style::default().fg(theme.fg_muted)),
                    Span::styled(
                        format!(" {name}█ "),
                        Style::default()
                            .fg(theme.accent_fg)
                            .bg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                ]),
                Line::from(""),
                Line::from(Span::styled(
                    " Enter 确认 │ Esc 取消",
                    Style::default().fg(theme.fg_subtle),
                )),
            ];
            frame.render_widget(
                Paragraph::new(lines).style(Style::default().bg(theme.modal_bg)),
                inner,
            );
        }
        Modal::MoveApi {
            options, selected, ..
        } => {
            let height = (options.len() as u16 + 5).clamp(8, 22);
            let popup = centered_rect(60, height, area);
            frame.render_widget(Clear, popup);
            let block = Block::default()
                .title(Span::styled(
                    " 移动 API 到分组 / 作用域 ",
                    Style::default()
                        .fg(theme.accent)
                        .add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border_focused))
                .style(Style::default().bg(theme.modal_bg).fg(theme.fg));
            let inner = block.inner(popup);
            frame.render_widget(block, popup);

            let items: Vec<ListItem> = options
                .iter()
                .enumerate()
                .map(|(i, opt)| {
                    let style = if i == *selected {
                        Style::default()
                            .fg(theme.accent_fg)
                            .bg(theme.accent)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(theme.fg).bg(theme.modal_bg)
                    };
                    ListItem::new(Line::from(format!("  {} ", opt.label))).style(style)
                })
                .collect();
            frame.render_widget(
                List::new(items).style(Style::default().bg(theme.modal_bg)),
                inner,
            );
        }
        Modal::DeleteConfirm { label, .. } => {
            let popup = centered_rect(56, 8, area);
            frame.render_widget(Clear, popup);
            let block = Block::default()
                .title(Span::styled(
                    " 确认删除 ",
                    Style::default()
                        .fg(theme.danger)
                        .add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border_danger))
                .style(Style::default().bg(theme.modal_bg).fg(theme.fg));
            let inner = block.inner(popup);
            frame.render_widget(block, popup);

            let lines = vec![
                Line::from(""),
                Line::from(Span::styled(
                    format!("  确定永久删除 {label} 吗？"),
                    Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    "  [y / Enter] 确认删除    [n / Esc] 取消",
                    Style::default()
                        .fg(theme.danger)
                        .add_modifier(Modifier::BOLD),
                )),
            ];
            frame.render_widget(
                Paragraph::new(lines).style(Style::default().bg(theme.modal_bg)),
                inner,
            );
        }
        Modal::SelectEnv { options, selected } => {
            let height = (options.len() as u16 + 5).clamp(8, 18);
            let popup = centered_rect(60, height, area);
            frame.render_widget(Clear, popup);
            let block = Block::default()
                .title(Span::styled(
                    " 选择环境变量文件 (--variables-file) ",
                    Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border_focused))
                .style(Style::default().bg(theme.modal_bg).fg(theme.fg));
            let inner = block.inner(popup);
            frame.render_widget(block, popup);

            let items: Vec<ListItem> = options
                .iter()
                .enumerate()
                .map(|(i, opt)| {
                    let label = opt
                        .as_ref()
                        .map(|e| e.label.as_str())
                        .unwrap_or("（不使用环境变量文件）");
                    let style = if i == *selected {
                        Style::default()
                            .fg(theme.accent_fg)
                            .bg(theme.accent)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(theme.fg).bg(theme.modal_bg)
                    };
                    ListItem::new(Line::from(format!("  {label} "))).style(style)
                })
                .collect();
            frame.render_widget(
                List::new(items).style(Style::default().bg(theme.modal_bg)),
                inner,
            );
        }
        Modal::SelectTheme { selected, .. } => {
            let presets = ThemePreset::all();
            let height = (presets.len() as u16 + 5).clamp(10, 16);
            let popup = centered_rect(64, height, area);
            frame.render_widget(Clear, popup);
            let block = Block::default()
                .title(Span::styled(
                    t(
                        lang,
                        " 选择主题色卡（j/k 实时预览 · Enter 保存 · Esc 取消） ",
                        " Select Theme (j/k Preview · Enter Save · Esc Cancel) ",
                    ),
                    Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border_focused))
                .style(Style::default().bg(theme.modal_bg).fg(theme.fg));
            let inner = block.inner(popup);
            frame.render_widget(block, popup);

            let items: Vec<ListItem> = presets
                .iter()
                .enumerate()
                .map(|(i, preset)| {
                    let is_cur = i == *selected;
                    let marker = if is_cur { "▎ " } else { "  " };
                    let line = Line::from(vec![
                        Span::styled(
                            format!("{marker}{:<18}", preset.label()),
                            Style::default()
                                .fg(if is_cur { theme.accent_fg } else { theme.fg })
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(
                            preset.description(),
                            Style::default().fg(if is_cur {
                                theme.accent_fg
                            } else {
                                theme.fg_muted
                            }),
                        ),
                    ]);
                    let style = if is_cur {
                        Style::default().bg(theme.accent)
                    } else {
                        Style::default().bg(theme.modal_bg)
                    };
                    ListItem::new(line).style(style)
                })
                .collect();
            frame.render_widget(
                List::new(items).style(Style::default().bg(theme.modal_bg)),
                inner,
            );
        }
        Modal::Settings {
            selected,
            editing_global_dir,
        } => {
            let popup = centered_rect(78, 16, area);
            frame.render_widget(Clear, popup);
            let title = if editing_global_dir.is_some() {
                t(
                    lang,
                    " 编辑全局目录（Enter 保存 · Ctrl+U 清空 · Esc 取消） ",
                    " Edit Global Dir (Enter Save · Ctrl+U Clear · Esc Cancel) ",
                )
            } else {
                t(
                    lang,
                    " 设置 Settings（↑↓ 选择 · ←→ 调整 · Enter 确认 · Esc 关闭） ",
                    " Settings (↑↓ Select · ←→ Adjust · Enter Confirm · Esc Close) ",
                )
            };
            let block = Block::default()
                .title(Span::styled(
                    title,
                    Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(if editing_global_dir.is_some() {
                    theme.border_editing
                } else {
                    theme.border_focused
                }))
                .padding(Padding::new(1, 1, 1, 0))
                .style(Style::default().bg(theme.modal_bg).fg(theme.fg));
            let inner = block.inner(popup);
            frame.render_widget(block, popup);

            let global_dir_display = if let Some(buf) = editing_global_dir {
                format!("{buf}█")
            } else {
                format!(
                    "{}  ({})",
                    shorten_path(&app.config.global_dir.to_string_lossy(), 36),
                    t(lang, "Enter 修改", "Enter to edit")
                )
            };

            let rows: Vec<(&str, String)> = vec![
                (
                    t(lang, "界面语言", "Language"),
                    format!("‹ {} ›", app.language.label()),
                ),
                (
                    t(lang, "主题色卡", "Theme"),
                    format!("‹ {} ›", app.resolved_theme.label()),
                ),
                (
                    t(lang, "界面密度", "UI Density"),
                    format!("‹ {} ›", app.density.label(lang)),
                ),
                (
                    t(lang, "左侧栏宽度", "Sidebar Width"),
                    format!("‹ {}% ›", app.sidebar_percent),
                ),
                (
                    t(lang, "请求区比例", "Request Split"),
                    format!("‹ {}% ›", app.request_percent),
                ),
                (t(lang, "全局目录", "Global Dir"), global_dir_display),
                (
                    t(lang, "终端字号", "Font Size"),
                    t(
                        lang,
                        "由终端控制：⌘+ 放大 · ⌘- 缩小 · ⌘0 重置",
                        "Terminal controlled: ⌘+ / ⌘- / ⌘0",
                    )
                    .to_string(),
                ),
                (
                    t(lang, "快捷键与配置", "Config File"),
                    t(
                        lang,
                        "Enter 编辑 config.toml →",
                        "Enter to edit config.toml →",
                    )
                    .to_string(),
                ),
            ];

            let items: Vec<ListItem> = rows
                .into_iter()
                .enumerate()
                .map(|(i, (label, val))| {
                    let is_cur = i == *selected;
                    let marker = if is_cur { "▎ " } else { "  " };
                    let line = Line::from(vec![
                        Span::styled(
                            format!("{marker}{:<18}", label),
                            Style::default()
                                .fg(if is_cur { theme.accent_fg } else { theme.fg })
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(
                            val,
                            Style::default().fg(if is_cur {
                                theme.accent_fg
                            } else {
                                theme.fg_muted
                            }),
                        ),
                    ]);
                    let style = if is_cur {
                        Style::default().bg(theme.accent)
                    } else {
                        Style::default().bg(theme.modal_bg)
                    };
                    ListItem::new(line).style(style)
                })
                .collect();

            frame.render_widget(
                List::new(items).style(Style::default().bg(theme.modal_bg)),
                inner,
            );
        }
        Modal::Update { state, scroll } => {
            let popup = centered_rect(78, area.height.saturating_sub(6).max(14), area);
            frame.render_widget(Clear, popup);
            let block = Block::default()
                .title(Span::styled(
                    t(lang, " 检查更新 ", " Check for updates "),
                    Style::default()
                        .fg(theme.accent)
                        .add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border_focused))
                .style(Style::default().bg(theme.modal_bg).fg(theme.fg));
            let inner = block.inner(popup);
            frame.render_widget(block, popup);

            let mut lines: Vec<Line> = vec![
                Line::from(Span::styled(
                    format!(
                        "  {}: v{}",
                        t(lang, "当前版本", "Current"),
                        crate::update::current_version()
                    ),
                    Style::default().fg(theme.fg_muted),
                )),
                Line::from(""),
            ];

            match state {
                UpdateState::Checking => {
                    lines.push(Line::from(Span::styled(
                        t(lang, "  正在检查新版本…", "  Checking for updates…"),
                        Style::default().fg(theme.fg),
                    )));
                }
                UpdateState::UpToDate { latest } => {
                    lines.push(Line::from(Span::styled(
                        format!(
                            "  {} v{latest}",
                            t(lang, "已是最新版本", "Already up to date")
                        ),
                        Style::default().fg(theme.success),
                    )));
                }
                UpdateState::Available {
                    latest,
                    url,
                    changelog,
                } => {
                    lines.push(Line::from(Span::styled(
                        format!(
                            "  {} v{latest}",
                            t(lang, "发现新版本", "New version available")
                        ),
                        Style::default()
                            .fg(theme.warning)
                            .add_modifier(Modifier::BOLD),
                    )));
                    lines.push(Line::from(Span::styled(
                        format!("  {url}"),
                        Style::default().fg(theme.fg_muted),
                    )));
                    lines.push(Line::from(""));
                    if changelog.trim().is_empty() {
                        lines.push(Line::from(Span::styled(
                            t(
                                lang,
                                "  （该版本未提供更新日志）",
                                "  (No changelog provided)",
                            ),
                            Style::default().fg(theme.fg_muted),
                        )));
                    } else {
                        for line in changelog.lines() {
                            lines.push(Line::from(Span::styled(
                                format!("  {line}"),
                                Style::default().fg(theme.fg),
                            )));
                        }
                    }
                    lines.push(Line::from(""));
                    lines.push(Line::from(Span::styled(
                        t(
                            lang,
                            "  Enter 立即升级 · j/k 滚动 · Esc 关闭",
                            "  Enter to upgrade · j/k scroll · Esc close",
                        ),
                        Style::default().fg(theme.accent),
                    )));
                }
                UpdateState::Upgrading => {
                    lines.push(Line::from(Span::styled(
                        t(
                            lang,
                            "  正在下载、校验并替换二进制…",
                            "  Downloading, verifying and replacing the binary…",
                        ),
                        Style::default().fg(theme.fg),
                    )));
                }
                UpdateState::Done { version } => {
                    lines.push(Line::from(Span::styled(
                        format!("  {} v{version}", t(lang, "已升级到", "Upgraded to")),
                        Style::default()
                            .fg(theme.success)
                            .add_modifier(Modifier::BOLD),
                    )));
                    lines.push(Line::from(Span::styled(
                        t(
                            lang,
                            "  重新启动 hurt 即可生效",
                            "  Restart hurt to use the new version",
                        ),
                        Style::default().fg(theme.fg_muted),
                    )));
                }
                UpdateState::Failed { message } => {
                    lines.push(Line::from(Span::styled(
                        format!("  {}: {message}", t(lang, "失败", "Failed")),
                        Style::default().fg(theme.danger),
                    )));
                }
            }

            frame.render_widget(
                Paragraph::new(lines)
                    .scroll((*scroll, 0))
                    .wrap(Wrap { trim: false })
                    .style(Style::default().bg(theme.modal_bg)),
                inner,
            );
        }
        Modal::Help { scroll } => {
            let popup = centered_rect(76, area.height.saturating_sub(4).max(12), area);
            frame.render_widget(Clear, popup);
            let block = Block::default()
                .title(Span::styled(
                    t(
                        lang,
                        " 快捷键一览（实时同步 config.toml · j/k 滚动 · Esc 关闭） ",
                        " Keybindings (Synced with config.toml · j/k Scroll · Esc Close) ",
                    ),
                    Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border_focused))
                .style(Style::default().bg(theme.modal_bg).fg(theme.fg));
            let inner = block.inner(popup);
            frame.render_widget(block, popup);

            let mut lines = vec![
                Line::from(Span::styled(
                    format!(
                        "  {}: {}",
                        t(lang, "配置文件", "Config"),
                        app.config.config_path.display()
                    ),
                    Style::default().fg(theme.fg_muted),
                )),
                Line::from(Span::styled(
                    format!(
                        "  {}: {}",
                        t(lang, "全局目录", "Global dir"),
                        app.config.global_dir.display()
                    ),
                    Style::default().fg(theme.fg_muted),
                )),
                Line::from(""),
            ];

            let groups = [
                t(lang, "导航与焦点（类 Vim / Lazygit）", "Navigation & Focus"),
                t(lang, "执行与响应查看", "Execution & Response"),
                t(lang, "API 与分组管理", "API & Groups"),
                t(lang, "布局与系统", "Layout & System"),
            ];
            for group_name in groups {
                lines.push(Line::from(Span::styled(
                    format!("  ── {group_name} ──"),
                    Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
                )));
                for action in Action::all() {
                    if action.group_in(lang) != group_name {
                        continue;
                    }
                    let keys = app.config.keymap.keys_for(*action);
                    lines.push(Line::from(vec![
                        Span::styled(
                            format!("    {:<18}", keys),
                            Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(action.label_in(lang), Style::default().fg(theme.fg_muted)),
                    ]));
                }
                lines.push(Line::from(""));
            }

            frame.render_widget(
                Paragraph::new(lines)
                    .style(Style::default().bg(theme.modal_bg))
                    .scroll((*scroll, 0)),
                inner,
            );
        }
    }
}

fn highlight_hurl_line(line: &str, theme: &Theme) -> Vec<Span<'static>> {
    let trimmed = line.trim_start();
    if trimmed.starts_with('#') {
        return vec![Span::styled(
            line.to_string(),
            Style::default().fg(theme.syntax_comment),
        )];
    }
    if trimmed.starts_with('[') && trimmed.ends_with(']') {
        return vec![Span::styled(
            line.to_string(),
            Style::default()
                .fg(theme.syntax_section)
                .add_modifier(Modifier::BOLD),
        )];
    }
    if trimmed.starts_with("HTTP") {
        return vec![Span::styled(
            line.to_string(),
            Style::default()
                .fg(theme.syntax_http_status)
                .add_modifier(Modifier::BOLD),
        )];
    }
    if let Some((first, rest)) = trimmed.split_once(' ') {
        let upper = first.to_ascii_uppercase();
        if matches!(
            upper.as_str(),
            "GET" | "POST" | "PUT" | "DELETE" | "PATCH" | "HEAD" | "OPTIONS"
        ) {
            return vec![
                Span::styled(
                    format!("{first} "),
                    Style::default()
                        .fg(theme.method_color(&upper))
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(rest.to_string(), Style::default().fg(theme.syntax_url)),
            ];
        }
    }
    if !trimmed.starts_with('{') && !trimmed.starts_with('"') {
        if let Some((key, val)) = line.split_once(':') {
            if !key.trim().contains(' ') {
                return vec![
                    Span::styled(
                        format!("{key}:"),
                        Style::default().fg(theme.syntax_header_key),
                    ),
                    Span::styled(val.to_string(), Style::default().fg(theme.fg)),
                ];
            }
        }
    }
    vec![Span::styled(
        line.to_string(),
        Style::default().fg(theme.fg),
    )]
}

fn highlight_json_line(line: &str, theme: &Theme) -> Line<'static> {
    let trimmed = line.trim_start();
    let indent_len = line.len() - trimmed.len();
    let indent = line[..indent_len].to_string();

    if let Some(rest) = trimmed.strip_prefix('"') {
        if let Some(colon_pos) = rest.find("\":") {
            let key_part = &rest[..colon_pos];
            let after = &rest[colon_pos + 2..];
            return Line::from(vec![
                Span::raw(indent),
                Span::styled(
                    format!("\"{key_part}\""),
                    Style::default().fg(theme.json_key),
                ),
                Span::styled(":", Style::default().fg(theme.fg_subtle)),
                highlight_json_value(after, theme),
            ]);
        }
    }

    Line::from(vec![
        Span::raw(indent),
        highlight_json_value(trimmed, theme),
    ])
}

fn highlight_json_value(val: &str, theme: &Theme) -> Span<'static> {
    let trimmed = val.trim();
    let color = if trimmed.starts_with('"') {
        theme.json_string
    } else if trimmed.starts_with("true") || trimmed.starts_with("false") {
        theme.json_bool
    } else if trimmed.starts_with("null") {
        theme.json_null
    } else if trimmed
        .chars()
        .next()
        .map(|c| c.is_ascii_digit() || c == '-')
        .unwrap_or(false)
    {
        theme.json_number
    } else {
        theme.fg
    };
    Span::styled(val.to_string(), Style::default().fg(color))
}

fn short_method(method: &str) -> &str {
    match method.to_ascii_uppercase().as_str() {
        "DELETE" => "DEL",
        "PATCH" => "PAT",
        "OPTIONS" => "OPT",
        "POST" => "POST",
        "GET" => "GET",
        "PUT" => "PUT",
        "HEAD" => "HEAD",
        _ => "HTTP",
    }
}

fn format_bytes(bytes: usize) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

fn shorten_path(path: &str, max_chars: usize) -> String {
    let count = path.chars().count();
    if count <= max_chars {
        return path.to_string();
    }
    let tail: String = path.chars().skip(count - max_chars + 1).collect();
    format!("…{tail}")
}

fn display_relative_path(
    api_path: &std::path::Path,
    local_root: &std::path::Path,
    global_root: &std::path::Path,
    lang: Language,
) -> String {
    if let Ok(rel) = api_path.strip_prefix(local_root) {
        return format!("[{}] {}", t(lang, "当前", "Local"), rel.display());
    }
    if let Ok(rel) = api_path.strip_prefix(global_root) {
        return format!("[{}] {}", t(lang, "全局", "Global"), rel.display());
    }
    api_path.display().to_string()
}

fn char_display_width(ch: char) -> usize {
    if ch.is_ascii() {
        1
    } else {
        2
    }
}

fn centered_rect(width_percent: u16, height: u16, area: Rect) -> Rect {
    let popup_height = height.min(area.height.saturating_sub(2)).max(5);
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(area.height.saturating_sub(popup_height) / 2),
            Constraint::Length(popup_height),
            Constraint::Min(0),
        ])
        .split(area);

    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - width_percent) / 2),
            Constraint::Percentage(width_percent),
            Constraint::Percentage((100 - width_percent) / 2),
        ])
        .split(vertical[1]);

    horizontal[1]
}
