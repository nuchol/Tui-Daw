use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Clear, Paragraph}
};

use crate::{
    input::{Input, Mode}, log, log::LogData,
    model::viewctx::ViewCtx, theme::{ResolvedTheme, ThemeKey}
};

pub struct CommandLine;
impl CommandLine {
    pub fn render(
        frame: &mut Frame,
        area: Rect,
        input: &mut Input,
        ctx: ViewCtx,
    ) {
        if !input.command_expanded {
            frame.render_widget(Paragraph::new(
                Self::format_line(input, area.width, ctx.theme)),
                area,
            );
        } else {
            log::with_logs(|logs| {
                let num_logs = logs.len().min(frame.area().height.saturating_sub(1).into());
                let overlay = Rect {
                    x: area.x,
                    y: area.bottom().saturating_sub(num_logs as u16 + 1),
                    width: area.width,
                    height: num_logs as u16 + 1,
                };

                let max_offset = logs.len() - num_logs;
                input.command_offset = input.command_offset.min(max_offset);
                let end = logs.len() - input.command_offset;
                let start = end - num_logs;

                let mut lines: Vec<Line> = logs.range(start..end)
                    .map(|l| Line::from(Self::style_log(l, ctx.theme, true)))
                    .collect();

                lines.push(Line::styled(
                    "Press any key to continue",
                    ctx.theme.get(ThemeKey::Hint)
                ));

                frame.render_widget(Clear, overlay);
                frame.render_widget(Paragraph::new(lines), overlay);
            });
        }
    }

    fn format_line<'a>(
        input: &'a Input,
        width: u16,
        theme: &ResolvedTheme,
    ) -> Line<'a> {
        let mode_span = Self::get_mode(&input.mode, theme);

        let content = match input.mode {
            Mode::Command => Self::command_line(
                &input.command_buffer,
                input.command_cursor,
                theme
            ),

            _ => vec![match log::last() {
                Some(data) => Self::style_log(&data, theme, false),
                None => Span::default(),
            }],
        };

        let right = input.display_op();
        let content_len: usize = content.iter().map(|s| s.content.len()).sum();
        let mode_len: usize = mode_span.iter().map(|s| s.content.len()).sum();
        let spacing = mode_len + content_len + right.len();

        let mut spans = mode_span;
        spans.push(Span::raw(" "));
        spans.extend(content);
        spans.push(Span::raw(" ".repeat((width as usize).saturating_sub(spacing))));
        spans.push(Span::raw(right));

        Line::from(spans)
    }

    fn command_line<'a>(
        cmd: &'a str,
        cursor: usize,
        theme: &ResolvedTheme
    ) -> Vec<Span<'a>> {
        let (before, after) = cmd.split_at(cursor.min(cmd.len()));

        vec![
            Span::raw(":"),
            Span::raw(before.to_string()),
            Span::styled(
                after.chars().next().unwrap_or(' ').to_string(),
                theme.get(ThemeKey::Cursor)
            ),
            Span::raw(
                after.chars().skip(1).collect::<String>()
            ),
        ]
    }

    fn style_log(
        data: &LogData,
        theme: &ResolvedTheme,
        timestamp: bool
    ) -> Span<'static> {
        let style = match data.level {
            log::LogLevel::INFO => theme.get(ThemeKey::Normal),
            log::LogLevel::WARN => theme.get(ThemeKey::WarnMsg),
            log::LogLevel::ERROR => theme.get(ThemeKey::ErrorMsg),
        };

        let msg = if timestamp {
            format!("{}: {}",
                data.timestamp.format("%H:%M:%S"),
                data.msg
            )
        } else {
            data.msg.clone()
        };

        Span::styled(msg, style)
    }

    fn get_mode<'a>(
        mode: &'a Mode,
        theme: &ResolvedTheme
    ) -> Vec<Span<'a>> {
        let style = match mode {
            Mode::Normal => theme.get(ThemeKey::ModeNormal),
            Mode::Insert => theme.get(ThemeKey::ModeInsert),
            Mode::Command => theme.get(ThemeKey::ModeCommand),
            Mode::Visual => theme.get(ThemeKey::ModeVisual),
        };

        vec![Span::styled(format!(" {} ",
            mode.to_string().to_uppercase()), style),
            Span::styled("", Style::default().fg(style.bg.unwrap_or(Color::Reset))),
        ]
    }
}
