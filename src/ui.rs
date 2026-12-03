//! User interface module for vampirat-anti-dpi
//!
//! Provides interactive console UI inspired by pnpm and pip.
//! Features include:
//! - Strategy discovery display
//! - Installation progress
//! - Test results visualization
//! - Configuration editor

use crossterm::{
    cursor,
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{self, DisableLineWrap, EnableLineWrap, Resize},
    Attribute, Color,
};
use ratatui::{
    prelude::*,
    layout::{Constraint, Direction, Layout},
    style::{Color as RatatuiColor, Modifier},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Row, Table, Tabs},
};
use std::io::{self, Write};
use tracing::debug;

/// Main UI component
pub struct UI {
    /// Terminal dimensions
    size: Size,
    
    /// Current view
    view: View,
    
    /// List state for strategy selection
    list_state: ListState,
    
    /// Tab index
    selected_tab: usize,
    
    /// Search query
    search_query: String,
    
    /// Whether to show help
    show_help: bool,
}

impl UI {
    /// Create a new UI instance
    pub fn new() -> Result<Self, String> {
        let size = terminal::size().map_err(|e| e.to_string())?;
        
        Ok(Self {
            size,
            view: View::Dashboard,
            list_state: ListState::default(),
            selected_tab: 0,
            search_query: String::new(),
            show_help: false,
        })
    }

    /// Enter terminal UI mode
    pub fn enter(&self) -> Result<(), String> {
        terminal::enter_raw_mode().map_err(|e| e.to_string())?;
        execute!(
            io::stdout(),
            DisableLineWrap,
            EnableMouseCapture,
        ).map_err(|e| e.to_string())?;
        
        Ok(())
    }

    /// Exit terminal UI mode
    pub fn exit(&self) -> Result<(), String> {
        execute!(
            io::stdout(),
            DisableMouseCapture,
            DisableLineWrap,
            EnableMouseCapture,
            cursor::Show,
        ).map_err(|e| e.to_string())?;
        terminal::restore().map_err(|e| e.to_string())?;
        
        Ok(())
    }

    /// Run the main UI loop
    pub fn run(&mut self) -> Result<Command, String> {
        self.enter()?;
        
        let mut terminal = crossterm::terminal::ConstrainedTerminal::new(
            io::stdout(),
            self.size
        ).map_err(|e| e.to_string())?;
        
        let mut last_size = self.size;
        
        loop {
            // Check for terminal resize
            if let Ok(size) = terminal::size() {
                if size != last_size {
                    last_size = size;
                    terminal.resize(size).map_err(|e| e.to_string())?;
                    terminal.draw(|frame| self.draw(frame)).map_err(|e| e.to_string())?;
                }
            }

            // Handle input
            if event::poll(std::time::Duration::from_millis(100))
                .map_err(|e| e.to_string())?
            {
                if let Event::Key(key) = event::read().map_err(|e| e.to_string())? {
                    match key.code {
                        KeyCode::Char('q') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            self.exit()?;
                            return Ok(Command::Quit);
                        }
                        KeyCode::Esc => {
                            self.show_help = false;
                        }
                        KeyCode::Tab | KeyCode::Char('t') => {
                            self.next_tab();
                        }
                        KeyCode::Down | KeyCode::Char('j') => {
                            self.move_down();
                        }
                        KeyCode::Up | KeyCode::Char('k') => {
                            self.move_up();
                        }
                        KeyCode::Enter | KeyCode::Char(' ') => {
                            // Execute selected action
                        }
                        KeyCode::Char('/') => {
                            self.show_search();
                        }
                        KeyCode::Char('?') => {
                            self.toggle_help();
                        }
                        _ => {
                            // Handle search input
                        }
                    }
                }
            }

            // Redraw
            terminal.draw(|frame| self.draw(frame)).map_err(|e| e.to_string())?;
        }
    }

    /// Draw the UI
    fn draw(&self, frame: &mut Frame) {
        // Clear frame
        frame.clear();
        
        // Draw view
        match self.view {
            View::Dashboard => self.draw_dashboard(frame),
            View::Strategies => self.draw_strategies(frame),
            View::Install => self.draw_install(frame),
            View::Test => self.draw_test(frame),
            View::Help => self.draw_help(frame),
        }
    }

    /// Draw dashboard view
    fn draw_dashboard(&self, frame: &mut Frame) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(20),
                Constraint::Length(3),
            ])
            .margin(1)
            .split(frame.area());

        // Header
        self.draw_header(frame, chunks[0]);

        // Main content
        self.draw_main_content(frame, chunks[1]);

        // Footer
        self.draw_footer(frame, chunks[2]);
    }

    /// Draw header
    fn draw_header(&self, frame: &mut Frame, area: Rect) {
        let header = Paragraph::new("vampirat-anti-dpi - Anti-DPI Strategy Manager")
            .style(Style::default().fg(RatatuiColor::Cyan).add_modifier(Modifier::BOLD))
            .block(Block::default().borders(Borders::ALL));
        
        frame.render_widget(header, area);
    }

    /// Draw main content
    fn draw_main_content(&self, frame: &mut Frame, area: Rect) {
        let tabs = ["Dashboard", "Strategies", "Install", "Test", "Help"];
        let tab_titles: Vec<Span> = tabs
            .iter()
            .map(|t| {
                if self.selected_tab == 0 {
                    Span::styled(*t, Style::default().fg(RatatuiColor::Cyan).add_modifier(Modifier::BOLD))
                } else {
                    Span::raw(*t)
                }
            })
            .collect();

        let tabs_widget = Tabs::new(tab_titles)
            .block(Block::default().borders(Borders::ALL))
            .select(self.selected_tab);

        frame.render_widget(tabs_widget, area);
    }

    /// Draw footer
    fn draw_footer(&self, frame: &mut Frame, area: Rect) {
        let footer = Paragraph::new(
            "Press ? for help | / for search | q to quit"
        )
        .style(Style::default().fg(RatatuiColor::DarkGray))
        .block(Block::default().borders(Borders::ALL));
        
        frame.render_widget(footer, area);
    }

    /// Draw strategies view
    fn draw_strategies(&self, frame: &mut Frame) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Min(15),
            ])
            .split(frame.area());

        // Search bar
        let search = Paragraph::new(format!("Search: {}", self.search_query))
            .style(Style::default().fg(RatatuiColor::Cyan));
        frame.render_widget(search, chunks[0]);

        // Filters
        let filters = Paragraph::new("Filters: All | HTTP | TLS | UDP | Custom")
            .style(Style::default().fg(RatatuiColor::DarkGray));
        frame.render_widget(filters, chunks[1]);

        // Strategy list
        self.draw_strategy_list(frame, chunks[2]);
    }

    /// Draw strategy list
    fn draw_strategy_list(&self, frame: &mut Frame, area: Rect) {
        let strategies = vec![
            "default-http",
            "tls-fallback",
            "udp-relay",
            "mixed-mode",
        ];

        let items: Vec<ListItem> = strategies
            .iter()
            .map(|s| {
                ListItem::new(format!("{} [http]", s))
            })
            .collect();

        let list = List::new(items)
            .block(Block::default().borders(Borders::ALL).title("Available Strategies"));

        frame.render_widget(list, area);
    }

    /// Draw install view
    fn draw_install(&self, frame: &mut Frame) {
        let content = Paragraph::new(
            "Install strategies with:\n\n  vampirat-anti-dpi install <strategy>\n\n  vampirat-anti-dpi install --all\n\n  vampirat-anti-dpi install --latest"
        )
        .style(Style::default().fg(RatatuiColor::Green))
        .block(Block::default().borders(Borders::ALL).title("Installation"));

        frame.render_widget(content, frame.area());
    }

    /// Draw test view
    fn draw_test(&self, frame: &mut Frame) {
        let content = Paragraph::new(
            "Test strategies against targets:\n\n  vampirat-anti-dpi test <strategy> -t <target>\n\n  vampirat-anti-dpi test --all -t example.com"
        )
        .style(Style::default().fg(RatatuiColor::Yellow))
        .block(Block::default().borders(Borders::ALL).title("Testing"));

        frame.render_widget(content, frame.area());
    }

    /// Draw help view
    fn draw_help(&self, frame: &mut Frame) {
        let help_text = "vampirat-anti-dpi Help\n\nCommands:\n  install   Install strategies\n  uninstall Uninstall strategies\n  list      List strategies\n  search    Search strategies\n  test      Test strategies\n  status    Show status\n  update    Update package database\n\nShortcuts:\n  q         Quit\n  ?         Toggle help\n  /         Search\n  Tab       Switch tab\n  j/Down    Move down\n  k/Up      Move up\n  Space     Select";

        let help = Paragraph::new(help_text)
            .style(Style::default().fg(RatatuiColor::White))
            .block(Block::default().borders(Borders::ALL).title("Help - Press Esc to return"));

        frame.render_widget(help, frame.area());
    }

    /// Switch to next tab
    fn next_tab(&mut self) {
        self.selected_tab = (self.selected_tab + 1) % 5;
        self.view = match self.selected_tab {
            0 => View::Dashboard,
            1 => View::Strategies,
            2 => View::Install,
            3 => View::Test,
            _ => View::Help,
        };
    }

    /// Move selection down
    fn move_down(&mut self) {
        if let View::Strategies = self.view {
            let state = self.list_state_mut();
            let i = match state.selected() {
                Some(i) => {
                    if i >= self.strategies_count() - 1 {
                        0
                    } else {
                        i + 1
                    }
                }
                None => 0,
            };
            state.select(Some(i));
        }
    }

    /// Move selection up
    fn move_up(&mut self) {
        if let View::Strategies = self.view {
            let state = self.list_state_mut();
            let i = match state.selected() {
                Some(i) => {
                    if i == 0 {
                        self.strategies_count() - 1
                    } else {
                        i - 1
                    }
                }
                None => 0,
            };
            state.select(Some(i));
        }
    }

    /// Show search interface
    fn show_search(&mut self) {
        self.view = View::Strategies;
    }

    /// Toggle help view
    fn toggle_help(&mut self) {
        self.show_help = !self.show_help;
        if self.show_help {
            self.view = View::Help;
        } else {
            self.view = View::Dashboard;
        }
    }

    /// Get list state
    fn list_state_mut(&mut self) -> &mut ListState {
        self.list_state
    }

    /// Get strategies count
    fn strategies_count(&self) -> usize {
        4 // Placeholder
    }

    /// Get current command
    pub fn current_command(&self) -> Command {
        match self.view {
            View::Dashboard => Command::Dashboard,
            View::Strategies => Command::ListStrategies,
            View::Install => Command::Install,
            View::Test => Command::TestStrategies,
            View::Help => Command::ShowHelp,
        }
    }
}

/// Current view
#[derive(Clone, Copy, Debug)]
enum View {
    Dashboard,
    Strategies,
    Install,
    Test,
    Help,
}

/// UI Commands
#[derive(Clone, Copy, Debug)]
pub enum Command {
    Quit,
    Dashboard,
    ListStrategies,
    Install,
    TestStrategies,
    ShowHelp,
    Search(String),
    SelectStrategy(String),
}

/// Progress bar component
pub struct ProgressBar {
    /// Total
    pub total: u64,
    
    /// Current
    pub current: u64,
    
    /// Label
    pub label: String,
    
    /// Color
    pub color: Color,
}

impl ProgressBar {
    /// Create a new progress bar
    pub fn new(label: &str, total: u64) -> Self {
        Self {
            total,
            current: 0,
            label: label.to_string(),
            color: Color::Cyan,
        }
    }

    /// Update progress
    pub fn update(&mut self, current: u64) {
        self.current = current;
    }

    /// Draw progress bar
    pub fn draw(&self, area: Rect, terminal: &mut impl ratatui::backend::Backend) {
        let percentage = if self.total > 0 {
            self.current as f64 / self.total as f64 * 100.0
        } else {
            0.0
        };

        let text = format!("{}: {:.0}% ({}/{})", self.label, percentage, self.current, self.total);
        
        let mut bar = Paragraph::new(text);
        terminal.draw(|frame| {
            frame.render_widget(bar, area);
        }).ok();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ui_creation() {
        let ui = UI::new();
        assert!(ui.is_ok());
    }
}
