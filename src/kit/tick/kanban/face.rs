use super::flow::away;
use super::item::{level, level_name, near, CardPerson, KanbanCard};
use super::live::{Deed, Draft, Job, Kit, Way, What};
use crate::kit::many_css::{hue, ring};
use crate::kit::picker::Date;
use crate::kit::tick::badge::words::priority;
use crate::kit::tick::{button, part, plural, sign, Act, Part};
use crate::kit::{initials, number};
use crate::{icons, Color, Visual};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pose {
    pub needle: String,
    pub first: bool,
    pub last: bool,
    pub before: Option<String>,
    pub after: Option<String>,
    pub open: bool,
    pub voted: bool,
    pub chosen: bool,
    pub writing: Option<String>,
    pub saving: bool,
    pub done: bool,
    pub bare: bool,
    pub ways: bool,
}

pub fn act(deed: Deed) -> Act {
    Act::Kanban(deed)
}

pub fn lit<N>(part: Part<N>, text: &str, needle: &str) -> Part<N> {
    let words: Vec<String> = needle.to_lowercase().split_whitespace().map(str::to_string).collect();
    let low = text.to_lowercase();
    if words.is_empty() || low.len() != text.len() {
        return part.say(text);
    }
    let mut spans: Vec<(usize, usize)> = words.iter().flat_map(|word| low.match_indices(word.as_str()).map(|(at, found)| (at, at + found.len())).collect::<Vec<_>>()).collect();
    spans.sort_unstable();
    let (mut part, mut at) = (part, 0);
    for (from, to) in spans {
        if from < at || !text.is_char_boundary(from) || !text.is_char_boundary(to) {
            continue;
        }
        if from > at {
            part = part.say(&text[at..from]);
        }
        part = part.add(super::super::part("mark", "ot-kb-mark").say(&text[from..to]));
        at = to;
    }
    if at < text.len() {
        part = part.say(&text[at..]);
    }
    part
}

pub fn avatar<N>(person: &CardPerson) -> Part<N> {
    let face = part("span", "ot-kb-face").set("data-hue", hue(Color::from_text(&person.name))).set("title", &person.name).say(initials(&person.name));
    match &person.image {
        Some(src) => face.add(part("img", "").set("src", src).set("alt", "").set("loading", "lazy").set("draggable", "false")),
        None => face,
    }
}

pub fn stack<N>(people: &[CardPerson], most: usize) -> Part<N> {
    let names = people.iter().map(|person| person.name.as_str()).collect::<Vec<_>>().join(", ");
    let shown = if people.len() > most { most.saturating_sub(1) } else { people.len() };
    let mut out = part("span", "ot-kb-stack").add(part("span", "sr-only").say(names)).add(part("span", "ot-kb-faces").set("aria-hidden", "true").all(people[..shown].iter().map(avatar)));
    if shown < people.len() {
        out = out.add(part("span", "ot-kb-face").set("data-more", "").set("aria-hidden", "true").say(format!("+{}", people.len() - shown)));
    }
    out
}

pub fn due_text(due: &str, today: Option<Date>) -> (String, &'static str) {
    let days = away(Some(due), today);
    let Some(date) = Date::parse(due) else { return (due.to_string(), "far") };
    let text = match days {
        Some(0) => "Today".to_string(),
        Some(1) => "Tomorrow".to_string(),
        Some(-1) => "Yesterday".to_string(),
        _ if today.map_or(true, |today| today.year == date.year) => near(date),
        _ => format!("{} {}", near(date), date.year),
    };
    let state = match days {
        Some(days) if days < 0 => "late",
        Some(days) if days <= 2 => "soon",
        _ => "far",
    };
    (text, state)
}

fn fact<N>(icon: impl Into<Visual>, text: impl Into<String>, says: impl Into<String>) -> Part<N> {
    part("span", "ot-kb-fact").add(sign("ot-kb-ic", icon)).add(part("span", "").set("aria-hidden", "true").say(text)).add(part("span", "sr-only").say(says))
}

fn kind_icon(kind: &str) -> (Visual, Color) {
    match kind.to_lowercase().as_str() {
        "bug" => (icons::bug().into(), Color::Red),
        "feature" | "story" => (icons::sparkles().into(), Color::Violet),
        "chore" | "task" => (icons::square_check().into(), Color::Sky),
        "epic" => (icons::zap().into(), Color::Fuchsia),
        "docs" => (icons::book().into(), Color::Teal),
        "idea" => (icons::rocket().into(), Color::Amber),
        "fix" => (icons::wrench().into(), Color::Orange),
        other => (icons::circle_dot().into(), Color::from_text(other)),
    }
}

pub fn rank_look(word: &str) -> (Visual, Color) {
    let known = priority(word);
    (known.icon.unwrap_or_else(|| icons::flag().into()), known.color.unwrap_or(Color::Stone))
}

pub fn kind_color(kind: &str) -> Color {
    kind_icon(kind).1
}

impl Kit {
    pub fn request(&self, state: &str) -> (Visual, Color) {
        match state.to_lowercase().split_whitespace().last().unwrap_or_default() {
            "merged" => (icons::git_merge().into(), Color::Violet),
            "draft" => (icons::git_pull_request_draft().into(), Color::Stone),
            "closed" => (icons::git_pull_request_closed().into(), Color::Red),
            _ => (icons::git_pull_request().into(), Color::Emerald),
        }
    }

    fn move_buttons<N>(&self, card: &KanbanCard, pose: &Pose) -> Part<N> {
        let base = self.card_id(&card.id);
        let one = |word: &str, way: Way, name: String, off: bool, icon: icons::Icon| {
            button("ot-kb-way", act(Deed::Shift(card.id.clone(), way))).set("id", format!("{base}-{word}")).set("aria-label", name).when(off, "disabled", "").on("pointerdown", act(Deed::Stay)).add(sign("ot-kb-ic", icon))
        };
        let to = |lane: &Option<String>| format!("Move {} to {}", card.title, lane.clone().unwrap_or_default());
        part("span", "ot-kb-ways")
            .add(one("up", Way::Up, format!("Move {} up", card.title), pose.first, icons::chevron_up()))
            .add(one("down", Way::Down, format!("Move {} down", card.title), pose.last, icons::chevron_down()))
            .add(one("left", Way::Left, to(&pose.before), pose.before.is_none(), icons::chevron_left()))
            .add(one("right", Way::Right, to(&pose.after), pose.after.is_none(), icons::chevron_right()))
    }

    fn name<N>(&self, card: &KanbanCard, pose: &Pose) -> Part<N> {
        if let Some(text) = &pose.writing {
            let draft = Draft::Title(card.id.clone());
            return part("input", "ot-kb-type")
                .key("typing")
                .set("id", self.draft_box(&draft))
                .set("type", "text")
                .set("value", text)
                .set("aria-label", format!("New title for {}", card.title))
                .set("autocomplete", "off")
                .on("pointerdown", act(Deed::Stay))
                .on("input", act(Deed::Typed))
                .on("keydown", act(Deed::TypeKey))
                .on("blur", act(Deed::TypeOut));
        }
        let opens = !pose.bare && (self.can("open") || self.p.onopen.is_some());
        let name = if opens { button("ot-kb-name", act(Deed::Show(card.id.clone()))).set("tabindex", "-1") } else { part("span", "ot-kb-name") };
        lit(name, &card.title, &pose.needle)
    }

    fn steps<N>(&self, card: &KanbanCard, pose: &Pose) -> Option<Part<N>> {
        let share = card.share()?;
        let done = card.steps.iter().filter(|(_, done)| *done).count();
        let text = if card.steps.is_empty() { format!("{}%", number(share.round())) } else { format!("{done}/{}", card.steps.len()) };
        let bar = part("span", "ot-kb-bar").set("aria-hidden", "true").add(part("i", "").set("data-full", if share >= 100.0 { "true" } else { "false" }).set("data-w", format!("{}", (share / 5.0).round() * 5.0)));
        let line = |tag: Part<N>| tag.add(sign("ot-kb-ic", icons::list_checks())).add(bar).add(part("b", "").say(text.clone()));
        if card.steps.is_empty() || pose.bare {
            return Some(line(part("span", "ot-kb-steps")).add(part("span", "sr-only").say("done")));
        }
        let head = line(button("ot-kb-steps", act(Deed::Steps(card.id.clone()))))
            .set("aria-expanded", pose.open.to_string())
            .set("aria-label", format!("Checklist, {done} of {} done", card.steps.len()))
            .on("pointerdown", act(Deed::Stay))
            .add(sign("ot-kb-turn", icons::chevron_down()));
        let list = part("ul", "ot-kb-todo").all(card.steps.iter().enumerate().map(|(at, (name, done))| part("li", "").add(self.step_box(card, at, name, *done))));
        Some(part("div", "ot-kb-check").when(pose.open, "data-open", "").add(head).add(if pose.open { part("div", "ot-kb-drop").add(list) } else { part("div", "ot-kb-drop") }))
    }

    pub fn step_box<N>(&self, card: &KanbanCard, at: usize, name: &str, done: bool) -> Part<N> {
        button("ot-kb-step", act(Deed::Tick(card.id.clone(), at)))
            .set("role", "checkbox")
            .set("aria-checked", done.to_string())
            .when(self.frozen(), "disabled", "")
            .on("pointerdown", act(Deed::Stay))
            .add(sign("ot-kb-box", icons::check()))
            .add(part("span", "").say(name))
    }

    fn foot<N>(&self, card: &KanbanCard, pose: &Pose) -> Option<Part<N>> {
        let mut facts: Vec<Part<N>> = Vec::new();
        if let Some(due) = &card.due {
            let (text, state) = due_text(due, self.today);
            let state = if pose.done { "far" } else { state };
            let says = if state == "late" { format!("overdue, was due {text}") } else { format!("due {text}") };
            facts.push(fact(if state == "late" { icons::circle_exclamation_point() } else { icons::calendar() }, text, says).set("data-due", state));
        }
        if let Some((done, total)) = card.tasks {
            facts.push(part("span", "ot-kb-fact").add(sign("ot-kb-ic", ring_of(done as usize, total as usize))).add(part("span", "").set("aria-hidden", "true").say(format!("{done}/{total}"))).add(part("span", "sr-only").say(format!("{done} of {total} sub-tasks done"))));
        }
        let mut count = |number: Option<u32>, icon: icons::Icon, one: &str, many: &str| {
            if let Some(number) = number {
                facts.push(fact(icon, number.to_string(), plural(number as usize, one, many)));
            }
        };
        count(card.comments, icons::message_circle(), "comment", "comments");
        count(card.files, icons::paperclip(), "file", "files");
        count(card.links, icons::link(), "link", "links");
        if let Some(votes) = card.votes {
            let still = pose.bare || self.frozen();
            let says = plural(votes as usize, "vote", "votes");
            facts.push(if still {
                fact(icons::thumbs_up(), votes.to_string(), says)
            } else {
                button("ot-kb-fact", act(Deed::Vote(card.id.clone())))
                    .set("data-vote", "")
                    .set("aria-pressed", pose.voted.to_string())
                    .set("aria-label", format!("Vote for {}, {says}", card.title))
                    .on("pointerdown", act(Deed::Stay))
                    .add(sign("ot-kb-ic", icons::thumbs_up()))
                    .add(part("b", "").key(votes.to_string()).say(votes.to_string()))
            });
        }
        if let Some(branch) = &card.branch {
            facts.push(part("span", "ot-kb-fact").set("data-branch", "").set("title", branch).add(sign("ot-kb-ic", icons::git_branch())).add(part("span", "").say(branch)));
        }
        if let Some(state) = &card.request {
            let (icon, color) = self.request(state);
            facts.push(part("span", "ot-kb-fact").set("data-hue", hue(color)).set("data-tint", "").add(sign("ot-kb-ic", icon)).add(part("span", "").say(state)));
        }
        if let Some(spent) = &card.spent {
            facts.push(fact(icons::timer(), spent, format!("{spent} spent")));
        }
        if let Some(days) = card.age.filter(|days| *days > 0 && self.has("fade")) {
            facts.push(fact(icons::clock(), format!("{days}d"), format!("{} without a change", plural(days as usize, "day", "days"))));
        }
        if let Some(points) = card.points {
            facts.push(part("span", "ot-kb-points").set("title", "Points").say(number(points)).add(part("span", "sr-only").say(if points == 1.0 { " point" } else { " points" })));
        }
        if facts.is_empty() && card.people.is_empty() {
            return None;
        }
        let mut foot = part("div", "ot-kb-foot").add(part("div", "ot-kb-facts").all(facts));
        if !card.people.is_empty() {
            foot = foot.add(stack(&card.people, 3));
        }
        Some(foot)
    }

    fn top<N>(&self, card: &KanbanCard, pose: &Pose) -> Option<Part<N>> {
        let mut top: Vec<Part<N>> = Vec::new();
        if let Some(icon) = &card.icon {
            top.push(sign("ot-kb-ic", icon.clone()));
        }
        if let Some(kind) = &card.kind {
            let (icon, color) = kind_icon(kind);
            top.push(part("span", "ot-kb-kind").set("data-hue", hue(color)).add(sign("ot-kb-ic", icon)).add(part("span", "").say(kind)));
        }
        if card.id != card.title && !card.id.starts_with(&card.title) {
            top.push(lit(part("span", "ot-kb-key"), &card.id, &pose.needle));
        }
        if let Some(parent) = &card.parent {
            top.push(part("span", "ot-kb-parent").add(sign("ot-kb-ic", icons::layers())).add(part("span", "").say(parent)));
        }
        if card.has("new") {
            top.push(part("span", "ot-kb-new").say("New"));
        }
        if card.has("locked") {
            top.push(part("span", "ot-kb-lock").add(sign("ot-kb-ic", icons::lock())).add(part("span", "sr-only").say("Locked")));
        }
        if let Some(status) = &card.status {
            let kind = crate::kit::tick::badge::words::state(status);
            top.push(part("span", "ot-kb-state").set("data-hue", hue(kind.color.unwrap_or_default())).say(status));
        }
        (!top.is_empty()).then(|| part("div", "ot-kb-top").all(top))
    }

    fn rank<N>(&self, card: &KanbanCard) -> Option<Part<N>> {
        let (icon, color) = rank_look(card.priority.as_ref()?);
        let name = level_name(level(card.priority.as_ref()?));
        Some(part("span", "ot-kb-rank").set("data-hue", hue(color)).set("title", format!("{name} priority")).add(sign("ot-kb-ic", icon)).add(part("span", "sr-only").say(format!("{name} priority"))))
    }

    pub fn card<N>(&self, card: &KanbanCard, pose: &Pose, own: Option<N>) -> Part<N> {
        let base = self.card_id(&card.id);
        let live = !pose.bare;
        let moves = live && !self.frozen() && !card.has("locked");
        let class = crate::tw("ot-kb-card", self.p.card_class.as_deref());
        let old = card.age.filter(|_| self.has("fade")).map(|days| if days >= 21 { "3" } else if days >= 14 { "2" } else if days >= 7 { "1" } else { "0" });
        let mut out = part("article", class)
            .put("data-hue", card.color.map(|color| hue(color).to_string()))
            .put("data-old", old.map(str::to_string))
            .when(card.has("locked"), "data-locked", "")
            .when(card.blocked.is_some(), "data-blocked", "")
            .when(pose.chosen, "data-chosen", "")
            .when(pose.saving, "aria-busy", "true")
            .when(pose.done, "data-done", "")
            .when(moves, "draggable", "true");
        if live {
            out = out.set("id", &base).set("tabindex", "-1").on("pointerdown", act(Deed::Press(card.id.clone(), false)));
            if self.can("menu") {
                out = out.on("contextmenu", act(Deed::Menu(What::Card(card.id.clone()), false)));
            }
            if moves {
                out = out.on("dragstart", act(Deed::Start(card.id.clone()))).on("dragend", act(Deed::End));
            }
            let half = |low: bool| part("span", if low { "ot-kb-low" } else { "ot-kb-hit" }).set("aria-hidden", "true").on("pointerover", act(Deed::Half(card.id.clone(), low))).on("dragenter", act(Deed::Half(card.id.clone(), low)));
            out = out.add(half(false)).add(half(true));
        }
        if let Some(cover) = &card.cover {
            out = out.add(part("img", "ot-kb-cover").set("src", cover).set("alt", "").set("loading", "lazy").set("draggable", "false"));
        }
        let mut tools: Vec<Part<N>> = Vec::new();
        if live && self.can("many") {
            tools.push(
                button("ot-kb-pick", act(Deed::Pick(card.id.clone())))
                    .set("role", "checkbox")
                    .set("tabindex", "-1")
                    .set("aria-checked", pose.chosen.to_string())
                    .set("aria-label", format!("Select {}", card.title))
                    .on("pointerdown", act(Deed::Stay))
                    .add(sign("ot-kb-box", icons::check())),
            );
        }
        if live && self.can("menu") {
            tools.push(
                button("ot-kb-dots", act(Deed::Menu(What::Card(card.id.clone()), true)))
                    .set("id", format!("{base}-menu"))
                    .set("tabindex", "-1")
                    .set("aria-label", format!("Actions for {}", card.title))
                    .set("aria-haspopup", "menu")
                    .on("pointerdown", act(Deed::Stay))
                    .add(sign("ot-kb-ic", icons::ellipsis())),
            );
        }
        if moves {
            tools.push(part("span", "ot-kb-grip").set("aria-hidden", "true").on("pointerdown", act(Deed::Press(card.id.clone(), true))).add(sign("ot-kb-ic", icons::grip_vertical())));
        }
        let name = self.name(card, pose);
        let mut line = part("div", "ot-kb-line");
        if card.has("done") || pose.done {
            line = line.add(sign("ot-kb-tick", icons::circle_check()));
        }
        line = line.add(name);
        if pose.ways && moves {
            line = line.add(self.move_buttons(card, pose));
        }
        let rank = self.rank(card);
        let mut body = part("div", "ot-kb-body");
        body = match self.top(card, pose) {
            Some(top) => body.add(top.all(rank)).add(line),
            None => body.add(line.all(rank)),
        };
        if let Some(text) = &card.text {
            body = body.add(lit(part("p", "ot-kb-text"), text, &pose.needle));
        }
        if !card.labels.is_empty() {
            body = body.add(part("div", "ot-kb-labels").all(card.labels.iter().map(|label| lit(part("span", "ot-kb-label").set("data-hue", hue(self.paint(label))), &label.name, &pose.needle))));
        }
        if let Some(why) = &card.blocked {
            body = body.add(part("p", "ot-kb-stop").add(sign("ot-kb-ic", icons::ban())).add(part("span", "").add(part("b", "").say("Blocked ")).say(why)));
        }
        if !card.fields.is_empty() {
            body = body.add(part("dl", "ot-kb-fields").all(card.fields.iter().map(|(name, value)| part("div", "").add(part("dt", "").say(name)).add(part("dd", "").say(value)))));
        }
        if let Some(own) = own {
            body = body.add(part("div", "ot-kb-own").on("pointerdown", act(Deed::Stay)).add(crate::kit::tick::Kid::Own(own)));
        }
        if let Some(steps) = self.steps(card, pose) {
            body = body.add(steps);
        }
        if let Some(foot) = self.foot(card, pose) {
            body = body.add(foot);
        }
        out = out.add(body);
        if !tools.is_empty() {
            out = out.add(part("div", "ot-kb-tools").all(tools));
        }
        if pose.saving {
            out = out.add(part("span", "ot-kb-saving").add(sign("ot-kb-ic", icons::loader_circle())).add(part("span", "sr-only").say("Saving")));
        }
        out
    }

    pub fn icon_button<N>(&self, class: &str, deed: Deed, label: impl Into<String>, icon: icons::Icon) -> Part<N> {
        let label = label.into();
        button(class, act(deed)).set("aria-label", &label).set("title", label).add(sign("ot-kb-ic", icon))
    }

    pub fn job_button<N>(&self, class: &str, job: Job, label: &str, icon: icons::Icon) -> Part<N> {
        button(class, act(Deed::Do(job))).add(sign("ot-kb-ic", icon)).add(part("span", "").say(label))
    }
}

pub fn ring_of(have: usize, want: usize) -> Visual {
    Visual::Svg(ring(have, want))
}
