use super::face::rank_look;
use super::flow::{away, NOBODY};
use super::item::{level, level_name, Deck, KanbanLane};
use super::live::{Field, Job, Kit, Mood, What};
use crate::{icons, Color, Visual};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub text: String,
    pub icon: Option<Visual>,
    pub color: Option<Color>,
    pub job: Option<Job>,
    pub on: Option<bool>,
    pub hint: Option<String>,
    pub face: bool,
    pub danger: bool,
}

fn head(text: &str) -> Row {
    Row { text: text.into(), ..Row::default() }
}

fn row(text: impl ToString, icon: impl Into<Visual>, job: Job) -> Row {
    Row { text: text.to_string(), icon: Some(icon.into()), job: Some(job), ..Row::default() }
}

impl Row {
    fn hint(mut self, hint: &str) -> Row {
        self.hint = Some(hint.into());
        self
    }

    fn job(mut self, job: Job) -> Row {
        self.job = Some(job);
        self
    }

    fn on(mut self, on: bool) -> Row {
        self.on = Some(on);
        self
    }

    fn color(mut self, color: Color) -> Row {
        self.color = Some(color);
        self
    }

    fn face(mut self) -> Row {
        self.face = true;
        self
    }

    fn danger(mut self) -> Row {
        self.danger = true;
        self
    }
}

fn title(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

pub fn field_name(field: &str) -> String {
    title(match field {
        "people" => "person",
        "labels" => "label",
        "due" => "due date",
        other => other,
    })
}

const SORTS: [&str; 7] = ["manual", "priority", "due", "title", "points", "votes", "progress"];

impl Kit {
    fn sorts(&self, deck: &Deck) -> Vec<&'static str> {
        let has = |sort: &str| {
            deck.0.iter().any(|card| match sort {
                "priority" => card.priority.is_some(),
                "due" => card.due.is_some(),
                "points" => card.points.is_some(),
                "votes" => card.votes.is_some(),
                "progress" => card.share().is_some(),
                _ => true,
            })
        };
        SORTS.into_iter().filter(|sort| has(sort)).collect()
    }

    pub fn fields(&self, deck: &Deck) -> Vec<String> {
        if let Some(given) = &self.p.groups {
            return given.0.clone();
        }
        let has = |field: &str| deck.0.iter().any(|card| !card.values(field).is_empty());
        let mut all: Vec<String> = ["person", "priority", "label", "kind", "parent", "status"].into_iter().filter(|field| has(field)).map(str::to_string).collect();
        for (name, _) in deck.0.iter().flat_map(|card| card.fields.iter()) {
            if !all.contains(name) {
                all.push(name.clone());
            }
        }
        all
    }

    pub fn filters(&self, deck: &Deck) -> Vec<(String, Vec<String>)> {
        let mut all = Vec::new();
        let ranks: Vec<String> = (1..=4).rev().filter(|rank| deck.0.iter().any(|card| card.priority.as_deref().map_or(0, level) == *rank)).map(|rank| level_name(rank).to_string()).collect();
        all.push(("priority".to_string(), ranks));
        all.push(("label".to_string(), self.labels(deck).into_iter().map(|label| label.name).collect()));
        let mut people: Vec<String> = self.people(deck).into_iter().map(|person| person.name).collect();
        if !people.is_empty() && deck.0.iter().any(|card| card.people.is_empty()) {
            people.push(NOBODY.into());
        }
        all.push(("person".to_string(), people));
        if deck.0.iter().any(|card| card.due.is_some()) {
            let mut words = vec!["Overdue", "Today", "This week", "Later", "No date"];
            if !deck.0.iter().any(|card| away(card.due.as_deref(), self.today).is_some_and(|days| days < 0)) {
                words.remove(0);
            }
            all.push(("due".to_string(), words.into_iter().map(str::to_string).collect()));
        }
        let mut kinds: Vec<String> = Vec::new();
        for kind in deck.0.iter().filter_map(|card| card.kind.clone()) {
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
        all.push(("kind".to_string(), kinds));
        all.retain(|(_, values)| !values.is_empty());
        all
    }

    fn lane_rows(&self, mood: &Mood, now: Option<&str>) -> Vec<Row> {
        let lanes = self.shown_lanes(mood);
        lanes.iter().map(|lane| Row { icon: lane.icon.clone(), ..head(&lane.title) }.job(Job::Lane(lane.id.clone())).color(self.tint(&lanes, lane)).on(now == Some(lane.id.as_str()))).collect()
    }

    pub fn tint(&self, lanes: &[KanbanLane], lane: &KanbanLane) -> Color {
        const TINTS: [Color; 6] = [Color::Stone, Color::Sky, Color::Violet, Color::Amber, Color::Rose, Color::Teal];
        let plain = self.p.look.color.unwrap_or(Color::Stone);
        lane.color.unwrap_or_else(|| {
            if lane.has("done") {
                return Color::Emerald;
            }
            let lively = self.has("pro") || self.has("heads") || self.has("stripe");
            let at = lanes.iter().position(|known| known.id == lane.id).unwrap_or(0);
            if lively { TINTS[at % TINTS.len()] } else { plain }
        })
    }

    pub fn rows(&self, mood: &Mood, what: &What) -> Vec<Row> {
        let deck = self.deck(mood);
        match what {
            What::Card(id) => self.card_rows(mood, &deck, id),
            What::Lane(id) => self.lane_menu(mood, &deck, id),
            What::Set(id, field) => self.set_rows(mood, &deck, id, *field),
            What::Move => {
                let mut rows = vec![head("Move to")];
                rows.extend(self.lane_rows(mood, None));
                rows
            }
            What::Group => {
                let now = self.group(mood);
                let mut rows = vec![head("Group by"), row("Nothing", icons::kanban(), Job::Group(None)).on(now.is_none())];
                rows.extend(self.fields(&deck).into_iter().map(|field| {
                    let icon = match field.as_str() {
                        "person" => icons::users(),
                        "priority" => icons::flag(),
                        "label" => icons::tag(),
                        "parent" => icons::layers(),
                        "kind" => icons::layout_grid(),
                        _ => icons::hash(),
                    };
                    row(field_name(&field), icon, Job::Group(Some(field.clone()))).on(now.as_deref() == Some(field.as_str()))
                }));
                rows
            }
            What::Sort => {
                let now = self.sort(mood);
                let mut rows = vec![head("Sort by")];
                rows.extend(self.sorts(&deck).into_iter().map(|sort| {
                    let icon = match sort {
                        "manual" => icons::grip_vertical(),
                        "priority" => icons::flag(),
                        "due" => icons::calendar(),
                        "votes" => icons::thumbs_up(),
                        "progress" => icons::list_checks(),
                        _ => icons::arrow_up_down(),
                    };
                    let (name, field) = if sort == "manual" { ("By hand".to_string(), None) } else { (field_name(sort), Some(sort.to_string())) };
                    row(name, icon, Job::Sort(field)).on(now.as_deref().unwrap_or("manual") == sort)
                }));
                rows
            }
            What::View => {
                let now = self.lay(mood);
                let mut rows = vec![head("Show as")];
                rows.extend([("board", "Board", icons::columns_3()), ("lines", "Compact board", icons::layout_list()), ("list", "List", icons::list())].into_iter().map(|(view, name, icon)| row(name, icon, Job::View(view.into())).on(now == view)));
                rows
            }
            What::Filter => {
                let sieve = self.sieve(mood);
                let mut rows = Vec::new();
                for (field, values) in self.filters(&deck) {
                    rows.push(head(&field_name(&field)));
                    let (people, labels) = (self.people(&deck), self.labels(&deck));
                    rows.extend(values.into_iter().map(|value| {
                        let on = sieve.picks.contains(&(field.clone(), value.clone()));
                        let job = Job::Only(field.clone(), value.clone());
                        match field.as_str() {
                            "person" if value == NOBODY => row("Nobody", icons::circle_dashed(), job),
                            "person" => {
                                let image = people.iter().find(|person| person.name == value).and_then(|person| person.image.clone()).unwrap_or_default();
                                row(&value, Visual::Text(image), job).face()
                            }
                            "priority" => {
                                let (icon, color) = rank_look(&value);
                                row(&value, icon, job).color(color)
                            }
                            "label" => row(&value, icons::tag(), job).color(labels.iter().find(|label| label.name == value).map_or(Color::Stone, |label| self.paint(label))),
                            "due" => row(&value, icons::calendar(), job),
                            _ => row(&value, icons::layout_grid(), job),
                        }
                        .on(on)
                    }));
                }
                if !sieve.is_empty() {
                    rows.push(head("Reset"));
                    rows.push(row("Show everything", icons::x(), Job::All));
                }
                rows
            }
        }
    }

    fn set_rows(&self, mood: &Mood, deck: &Deck, id: &str, field: Field) -> Vec<Row> {
        let Some(card) = deck.find(id) else { return Vec::new() };
        let set = |value: &str| Some(Job::Set(id.to_string(), field, value.to_string()));
        match field {
            Field::Lane => {
                let ids = self.shown_lanes(mood).into_iter().map(|lane| lane.id);
                self.lane_rows(mood, Some(card.lane.as_str())).into_iter().zip(ids).map(|(row, lane)| Row { job: set(&lane), ..row }).collect()
            }
            Field::Priority => {
                let now = card.priority.as_deref().map_or(0, level);
                (0..=4)
                    .rev()
                    .map(|rank| {
                        let (name, (icon, color)) = (level_name(rank), rank_look(level_name(rank)));
                        Row { text: name.into(), icon: Some(icon), color: Some(color), job: set(&name.to_lowercase()), on: Some(now == rank), ..Row::default() }
                    })
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    fn card_rows(&self, mood: &Mood, deck: &Deck, id: &str) -> Vec<Row> {
        let Some(card) = deck.find(id) else { return Vec::new() };
        let many = mood.chosen.len() > 1 && mood.chosen.iter().any(|known| known == id);
        let free = !self.frozen();
        let edit = self.can("edit");
        let mut rows = Vec::new();
        if many {
            rows.push(head(&format!("{} cards", mood.chosen.len())));
        }
        if !many && (self.can("open") || self.p.onopen.is_some()) {
            rows.push(row("Open", icons::panel_right_open(), Job::Open).hint("Enter"));
        }
        if !many && edit {
            rows.push(row("Rename", icons::pencil(), Job::Edit).hint("E"));
        }
        if self.can("add") {
            rows.push(row("Duplicate", icons::copy(), Job::Duplicate));
        }
        if self.can("many") {
            let on = mood.chosen.iter().any(|known| known == id);
            rows.push(row(if on { "Unselect" } else { "Select" }, icons::square_check(), Job::Pick).hint("X"));
        }
        if !many {
            rows.push(row("Copy key", icons::hash(), Job::Copy));
            if card.href.is_some() {
                rows.push(row("Copy link", icons::link(), Job::Link));
            }
        }
        if free && !card.has("locked") {
            rows.push(head("Move to"));
            rows.push(row("Top of the lane", icons::arrow_up(), Job::Top));
            rows.push(row("Bottom of the lane", icons::arrow_down(), Job::Bottom));
            rows.extend(self.lane_rows(mood, Some(card.lane.as_str())));
        }
        if edit {
            rows.push(head("Priority"));
            let now = card.priority.as_deref().map_or(0, level);
            rows.extend((0..=4).rev().map(|rank| {
                let (icon, color) = rank_look(level_name(rank));
                let hint = if rank == 0 { "0".to_string() } else { (5 - rank).to_string() };
                row(level_name(rank), icon, Job::Rank(rank)).color(color).on(now == rank).hint(&hint)
            }));
        }
        if let Some(actions) = self.p.actions.as_ref().filter(|actions| !actions.0.is_empty()) {
            rows.push(head("More"));
            rows.extend(actions.0.iter().enumerate().map(|(at, act)| Row { color: act.color, ..row(&act.name, act.icon.clone().unwrap_or_else(|| icons::zap().into()), Job::Own(at)) }));
        }
        if !card.has("locked") && (self.can("archive") || self.can("remove")) {
            rows.push(head(""));
            if self.can("archive") {
                rows.push(row("Archive", icons::archive(), Job::Archive));
            }
            if self.can("remove") {
                rows.push(row("Delete", icons::trash(), Job::Delete).hint("Del").danger());
            }
        }
        rows
    }

    fn lane_menu(&self, mood: &Mood, deck: &Deck, id: &str) -> Vec<Row> {
        let lanes = self.shown_lanes(mood);
        let Some(at) = lanes.iter().position(|lane| lane.id == id) else { return Vec::new() };
        let lane = &lanes[at];
        let have = deck.0.iter().filter(|card| card.lane == id).count();
        let mine = || id.to_string();
        let mut rows = Vec::new();
        if self.can("add") {
            rows.push(row("Add a card on top", icons::plus(), Job::Add(mine(), true)));
        }
        if self.can("edit") {
            rows.push(row("Rename", icons::pencil(), Job::Rename(mine())));
        }
        rows.push(row(if self.is_folded(mood, lane, have == 0) { "Unfold" } else { "Fold" }, icons::chevrons_right_left(), Job::Fold(mine())));
        if self.can("many") && have > 0 {
            rows.push(row("Select every card", icons::square_check(), Job::Every(mine())));
        }
        if self.can("sort") && have > 1 {
            rows.push(head("Keep sorted by"));
            rows.extend(self.sorts(deck).into_iter().map(|sort| {
                let (name, field) = if sort == "manual" { ("By hand".to_string(), None) } else { (field_name(sort), Some(sort.to_string())) };
                row(name, icons::arrow_up_down(), Job::Order(mine(), field)).on(lane.sort.as_deref().unwrap_or("manual") == sort)
            }));
        }
        if self.can("reorder") {
            rows.push(head("Lane"));
            if at > 0 {
                rows.push(row("Move left", icons::arrow_left(), Job::Shift(mine(), true)));
            }
            if at + 1 < lanes.len() {
                rows.push(row("Move right", icons::arrow_right(), Job::Shift(mine(), false)));
            }
        }
        if self.can("archive") && have > 0 {
            rows.push(row("Archive every card", icons::archive(), Job::Empty(mine())));
        }
        if self.can("reorder") && have == 0 && lanes.len() > 1 {
            rows.push(row("Remove the lane", icons::trash(), Job::Drop(mine())).danger());
        }
        rows
    }
}
