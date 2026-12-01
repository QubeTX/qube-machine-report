use super::{Action, Item, Menu, Page};
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    execute,
    terminal::{
        disable_raw_mode, enable_raw_mode, Clear, ClearType, EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};
use ratatui::{
    backend::CrosstermBackend,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{List, ListItem, ListState, Paragraph, Wrap},
    Frame, Terminal,
};
use std::io;
use tr300::Result;

struct ScreenGuard {
    alternate: bool,
    // Crossterm's Windows raw-mode reset enables several input flags unconditionally.
    // PowerShell hosts can enter with different flags, including VT output.
    #[cfg(windows)]
    modes: [(crossterm_winapi::ConsoleMode, u32); 2],
}

impl ScreenGuard {
    fn enter() -> io::Result<Self> {
        #[cfg(windows)]
        let modes = {
            use crossterm_winapi::{ConsoleMode, Handle};
            // MSYS/Cygwin terminals can have interactive pipes and an unrelated
            // CONOUT$. Use the actual standard handles to choose the interface.
            let snapshot = |handle: io::Result<Handle>| -> io::Result<_> {
                let console = ConsoleMode::from(handle?);
                let flags = console.mode()?;
                Ok((console, flags))
            };
            let unsupported = |err| io::Error::new(io::ErrorKind::Unsupported, err);
            [
                snapshot(Handle::input_handle()).map_err(unsupported)?,
                snapshot(Handle::output_handle()).map_err(unsupported)?,
            ]
        };
        enable_raw_mode()?;
        let mut guard = Self {
            alternate: false,
            #[cfg(windows)]
            modes,
        };
        #[cfg(windows)]
        {
            use winapi::um::wincon::{
                ENABLE_PROCESSED_OUTPUT, ENABLE_VIRTUAL_TERMINAL_PROCESSING, ENABLE_WINDOW_INPUT,
            };
            let [(input, _), (output, flags)] = &guard.modes;
            // Crossterm caches VT support for the process. Reapply the flag on each
            // visit because we restore the host's actual modes between visits.
            if let Err(error) = output
                .set_mode(flags | ENABLE_PROCESSED_OUTPUT | ENABLE_VIRTUAL_TERMINAL_PROCESSING)
            {
                if error.raw_os_error()
                    == Some(winapi::shared::winerror::ERROR_INVALID_PARAMETER as i32)
                {
                    return Err(io::Error::new(io::ErrorKind::Unsupported, error));
                }
                return Err(error);
            }
            input.set_mode(input.mode()? | ENABLE_WINDOW_INPUT)?;
        }
        guard.alternate = true;
        execute!(io::stdout(), EnterAlternateScreen)?;
        // We own the alternate screen. Clearing it directly avoids asking an
        // SSH terminal for a cursor-position reply before drawing the first frame.
        execute!(io::stdout(), Hide, Clear(ClearType::All), MoveTo(0, 0))?;
        Ok(guard)
    }
}

impl Drop for ScreenGuard {
    fn drop(&mut self) {
        if self.alternate {
            let _ = execute!(io::stdout(), Show, LeaveAlternateScreen);
        }
        let _ = disable_raw_mode();
        #[cfg(windows)]
        for (mode, flags) in &self.modes {
            let _ = mode.set_mode(*flags);
        }
    }
}

pub(super) fn run(menu: &mut Menu, colors: bool) -> Result<Action> {
    let _guard = match ScreenGuard::enter() {
        Ok(guard) => guard,
        Err(err) if err.kind() == io::ErrorKind::Unsupported => return menu.plain(),
        Err(err) => return Err(err.into()),
    };
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    loop {
        let items = menu.items(menu.page);
        terminal.draw(|frame| draw(frame, menu, &items, colors))?;
        if let Event::Key(key) = event::read()? {
            if let Some(action) = key_action(key, menu, &items) {
                match menu.choose(action) {
                    Ok(Some(done)) => return Ok(done),
                    Ok(None) => {}
                    Err(err) => menu.notice = err.to_string(),
                }
            }
        }
        // A resize event draws a new frame using the current terminal size.
    }
}

fn key_action(key: KeyEvent, menu: &mut Menu, items: &[Item]) -> Option<Action> {
    if key.kind == KeyEventKind::Release {
        return None;
    }
    let last = items.len() - 1;
    match key.code {
        KeyCode::Up | KeyCode::Char('k') => menu.selected = menu.selected.saturating_sub(1),
        KeyCode::Down | KeyCode::Char('j') => menu.selected = (menu.selected + 1).min(last),
        KeyCode::Home => menu.selected = 0,
        KeyCode::End => menu.selected = last,
        KeyCode::Enter if key.kind == KeyEventKind::Press => {
            return Some(items[menu.selected].action)
        }
        KeyCode::Left | KeyCode::Right if key.kind == KeyEventKind::Press => {
            return menu.cycle(
                items[menu.selected].action,
                key.code == KeyCode::Right,
                items.len(),
            )
        }
        KeyCode::Esc if key.kind == KeyEventKind::Press => return Some(Action::Back),
        KeyCode::Char('q') => return Some(Action::Quit),
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            return Some(Action::Quit)
        }
        _ => return None,
    }
    menu.notice.clear();
    None
}

fn draw(frame: &mut Frame, menu: &Menu, items: &[Item], colors: bool) {
    let area = frame.area();
    let pad = if area.width >= 34 { 2 } else { 0 };
    let width = area.width.saturating_sub(2 * pad).min(62);
    let height = area.height.min(15);
    let x = area.x + (area.width - width) / 2;
    let mut y = area.y + (area.height - height) / 2;
    let bottom = y + height;
    let accent = if colors {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default()
    };
    let bold = Style::default().add_modifier(Modifier::BOLD);

    let show_brand = height >= 14 && width >= 24;
    if show_brand {
        let brand = vec![
            Line::from(Span::styled("  __", accent)),
            Line::from(vec![
                Span::styled(" /_/|  ", accent),
                Span::styled("QubeTX", bold),
            ]),
            Line::from(vec![Span::styled(" |_|/  ", accent), Span::raw("TR-300")]),
        ];
        frame.render_widget(Paragraph::new(brand), Rect::new(x, y, width, 3));
        y += 4;
    }
    if height >= 4 {
        let title = if !show_brand && menu.page == Page::Settings {
            "TR-300 settings"
        } else {
            menu.page.title()
        };
        frame.render_widget(Paragraph::new(title).style(bold), Rect::new(x, y, width, 1));
        y += if height >= 10 { 2 } else { 1 };
    }
    let footer_height = u16::from(height >= 3);
    let hint_height = if height >= 10 {
        2
    } else {
        u16::from(!menu.notice.is_empty() && height >= 5)
    };
    let list_height = bottom.saturating_sub(y + footer_height + hint_height);
    let lines = items.iter().map(|item| {
        let content = width.saturating_sub(3) as usize;
        let gap = content.saturating_sub(item.label.len() + item.value.len());
        let line = Line::from(vec![
            Span::raw(item.label),
            Span::raw(" ".repeat(gap)),
            Span::styled(item.value, accent),
        ]);
        ListItem::new(line)
    });
    // Selection stays visible on short consoles, even with only one available row.
    let list = List::new(lines)
        .highlight_symbol("> ")
        .highlight_style(bold.add_modifier(Modifier::REVERSED));
    frame.render_stateful_widget(
        list,
        Rect::new(x, y, width, list_height),
        &mut ListState::default().with_selected(Some(menu.selected)),
    );

    let hint = if menu.notice.is_empty() {
        items[menu.selected].hint
    } else {
        &menu.notice
    };
    if hint_height != 0 {
        frame.render_widget(
            Paragraph::new(hint).wrap(Wrap { trim: true }),
            Rect::new(x, bottom - footer_height - hint_height, width, hint_height),
        );
    }
    if footer_height != 0 {
        let controls = match menu.page {
            Page::Settings if width >= 50 => "Up/Down Move   Left/Right Cycle   Enter   Esc Exit",
            Page::Settings if width >= 28 => "Up/Down Left/Right Enter Esc",
            Page::Settings => "Up/Dn Lt/Rt Enter Esc",
            _ if width >= 37 => "Arrows Move   Enter Select   Esc Back",
            _ => "Arrows Move  Enter  Esc",
        };
        frame.render_widget(
            Paragraph::new(controls).style(accent),
            Rect::new(x, bottom - 1, width, 1),
        );
    }
}
