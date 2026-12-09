use crate::{model::project::Project, theme::ResolvedTheme};

#[derive(Clone, Copy)]
pub struct ViewCtx<'a> {
    pub project: &'a Project,
    pub theme: &'a ResolvedTheme,
}
