use crate::{model::project::Project, theme::ResolvedTheme};

pub struct RenderCtx<'a> {
    pub project: &'a Project,
    pub theme: &'a ResolvedTheme,
}
