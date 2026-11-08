#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skill {
    Stack,
    Manifest,
}

impl Skill {
    pub fn named(name: &str) -> Option<Skill> {
        match name {
            "manifest" => Some(Skill::Manifest),
            _ => None,
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            Skill::Stack => include_str!("../skills/herdr-stack/SKILL.md"),
            Skill::Manifest => include_str!("../skills/herdr-stack-manifest/SKILL.md"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::agent::SKILL_COMMAND;

    #[test]
    fn the_manifest_skill_is_the_one_the_empty_state_asks_the_agent_to_run() {
        let name = SKILL_COMMAND.trim_start_matches('/');
        assert!(Skill::Manifest.text().contains(&format!("name: {name}\n")));
    }

    #[test]
    fn the_stack_skill_points_at_the_manifest_skill_by_its_real_name() {
        let name = SKILL_COMMAND.trim_start_matches('/');
        assert!(Skill::Stack.text().contains(&format!("`{name}`")));
    }

    #[test]
    fn only_the_manifest_skill_has_a_name_to_ask_for() {
        assert_eq!(Skill::named("manifest"), Some(Skill::Manifest));
        assert_eq!(Skill::named("stack"), None);
    }
}
