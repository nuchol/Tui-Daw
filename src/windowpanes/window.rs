use std::collections::HashMap;

use crate::input::{EditorCommand, LocalCommand, UniversalCommand};
use crate::model::viewctx::ViewCtx;
use crate::theme::ResolvedTheme;
use crate::windowpanes::splashscreen::SplashScreen;
use ratatui::{
    widgets::Clear,
    layout::{ Rect, Direction, Layout, Constraint },
    Frame,
};

pub trait Window {
    fn title(&self) -> &str;
    fn render(&mut self,
        frame: &mut Frame,
        area: Rect,
        focused: bool,
        ctx: ViewCtx,
    );
    fn handle_universal(&mut self, cmd: UniversalCommand, ctx: ViewCtx);
    fn handle_input(&mut self, cmd: LocalCommand, ctx: ViewCtx) -> Option<EditorCommand>;
}

pub enum LayoutNode {
    Window(usize),

    Split {
        direction: Direction,
        ratio: f32,
        first: Box<LayoutNode>,
        second: Box<LayoutNode>,
    },
}

#[derive(Clone, Copy)]
pub enum WindowPaneType {
    Popup(u16, u16),
    Direction { direction: Direction },
}

struct PopupMetadata {
    id: usize,
    dim: (u16, u16) // % of screen
}

pub struct WindowManager {
    focused: Option<usize>,
    windows: HashMap<usize, Box<dyn Window>>,
    layout_tree: LayoutNode,
    last_window_id: usize,
    popup_stack: Vec<PopupMetadata>,
}

impl WindowManager {
    pub fn new() -> Self {
        let base_id = 0;
        let mut windows: HashMap<usize, Box<dyn Window>> = HashMap::new();
        windows.insert(base_id, Box::new(SplashScreen::default()));

        Self {
            focused: Some(base_id),
            windows: windows,
            layout_tree: LayoutNode::Window(base_id),
            last_window_id: base_id,
            popup_stack: Vec::new(),
        }
    }

    fn push_window(&mut self, window: Box<dyn Window>) -> usize {
        self.last_window_id += 1;
        self.windows.insert(self.last_window_id, window);
        self.last_window_id
    }

    fn remove_window(&mut self, id: usize) -> Option<usize> {
        if self.windows.remove(&id).is_some() {
            Some(id)
        } else {
            None
        }
    }

    pub fn push_popup(&mut self, window: Box<dyn Window>, dim: (u16, u16)) {
        let id = self.push_window(window);
        self.popup_stack.push(PopupMetadata { id, dim });
    }

    pub fn pop_popup(&mut self) -> Option<usize> {
        if let Some(data) = self.popup_stack.pop() {
            self.remove_window(data.id)
        } else {
            None
        }
    }

    pub fn is_popup_active(&self) -> bool {
        !self.popup_stack.is_empty()
    }

    pub fn split_current_window(
        &mut self,
        direction: Direction,
        new_window: Box<dyn Window>,
    ) -> bool 
    {
        let Some(focus) = self.focused else { return false };

        let old_id = match Self::get_focused_node(&mut self.layout_tree, focus) {
            Some(LayoutNode::Window(id)) => *id,
            _ => return false,
        };

        let new_id = self.push_window(new_window);

        if let Some(node) = Self::get_focused_node(
            &mut self.layout_tree, focus
        ) {
            // Splashscreen is id 0, should be more robust
            if old_id == 0 {
                *node = LayoutNode::Window(new_id);
                self.set_focused(new_id);
                return true;
            }

            *node = LayoutNode::Split {
                direction: direction,
                ratio: 0.5,
                first: Box::new(LayoutNode::Window(old_id)),
                second: Box::new(LayoutNode::Window(new_id)),
            };

            self.set_focused(new_id);

            return true;
        }

        false
    }

    pub fn render_layout(&mut self, frame: &mut Frame, area: Rect, ctx: ViewCtx) {
        let popup_data = self.popup_stack.last();
        let focused = if let Some(data) = popup_data {
            Some(data.id)
        } else {
            self.focused
        };

        // Render tiled windows
        frame.render_widget(Clear, area);
        Self::do_render_layout(
            frame,
            &self.layout_tree,
            area,
            &mut self.windows,
            focused,
            ctx,
        );

        // Render popups
        if self.popup_stack.is_empty() { return; }
        if let Some(data) = popup_data {
            let popup = self.windows.get_mut(&data.id).unwrap();

            let popup_area = ResolvedTheme::centered_rect(data.dim.0, data.dim.1, area);
            let block = ctx.theme.window_border(popup.title(), focused == Some(data.id));

            frame.render_widget(Clear, popup_area);
            frame.render_widget(&block, popup_area);
            popup.render(frame, block.inner(popup_area), true, ctx);
        }
    }

    fn do_render_layout(
        frame: &mut Frame,
        node: &LayoutNode,
        area: Rect,
        windows: &mut HashMap<usize, Box<dyn Window>>,
        focused: Option<usize>,
        ctx: ViewCtx,
    ) {
        match node {
            LayoutNode::Window(id) => {
                let window = windows.get_mut(&id).unwrap();
                let is_focused = focused == Some(*id);

                // let block = UIStyle::window_border(window.title(), is_focused, theme);
                // frame.render_widget(&block, area);
                //
                // window.render(frame, block.inner(area), is_focused, theme);
                window.render(frame, area, is_focused, ctx);
            },

            LayoutNode::Split { direction, ratio, first, second } => {
                let layout = Layout::default()
                    .direction(*direction)
                    .constraints(vec![
                        Constraint::Percentage((ratio * 100.0) as u16),
                        Constraint::Length(1),
                        Constraint::Percentage(((1.0 - ratio) * 100.0) as u16),
                    ])
                    .split(area);

                frame.render_widget(ctx.theme.divider(direction), layout[1]);

                Self::do_render_layout(frame, &first,  layout[0], windows, focused, ctx);
                Self::do_render_layout(frame, &second, layout[2], windows, focused, ctx);
            }
        }
    }

    fn get_focused_node(node: &mut LayoutNode, focused: usize) -> Option<&mut LayoutNode> {
        match node {
            LayoutNode::Window(id) if *id == focused => Some(node),

            LayoutNode::Split { first, second, .. } => {
                Self::get_focused_node(first, focused)
                    .or_else(|| Self::get_focused_node(second, focused))
            }

            LayoutNode::Window(_) => None,
        }
    }

    pub fn set_focused(&mut self, id: usize) {
        self.focused = Some(id);
    }

    pub fn get_focused_mut(&mut self) -> Option<&mut Box<dyn Window>> {
        let popup_data = self.popup_stack.last();
        let focused = if let Some(data) = popup_data {
            Some(data.id)
        } else {
            self.focused
        };

        if let Some(id) = focused {
            let window = self.windows.get_mut(&id).unwrap();
            return Some(window);
        }

        None
    }

    pub fn handle_universal(&mut self, cmd: UniversalCommand, ctx: ViewCtx) {
        let focused = self.get_focused_mut();
        if let Some(window) = focused {
            window.handle_universal(cmd, ctx);
        }
    }

    pub fn handle_input(&mut self, cmd: LocalCommand, ctx: ViewCtx) -> Option<EditorCommand> {
        let focused = self.get_focused_mut();
        if let Some(window) = focused {
            return window.handle_input(cmd, ctx);
        }

        None
    }
}
