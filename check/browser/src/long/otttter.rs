use otttter_components::*;

pub fn metadata() -> Metadata {
    Metadata::new().title("Long lists")
}

pub fn page() -> Node {
    let busy = state(true);
    let names: Vec<String> = (0..1_200).map(|at| format!("City {at:04}")).collect();
    let events: Vec<Vec<String>> = names.iter().map(|name| vec![name.clone(), "Monday".to_string()]).collect();
    let pictures: Vec<String> = (0..600).map(|at| format!("/picture-{at}.jpg")).collect();
    let cards: Vec<Vec<String>> = vec![names.clone(), vec!["Other".to_string()]];
    let mut plans: Vec<Vec<String>> = events.iter().map(|row| vec![row[0].clone(), "yes".to_string()]).collect();
    plans.insert(0, vec!["Basics".to_string()]);
    let wave: Vec<f64> = (0..20_000).map(|at| if at == 9_999 { 999.0 } else { (f64::from(at) / 90.0).sin() * 10.0 }).collect();
    main![
        id: "main", class: "mx-auto grid max-w-5xl gap-10 p-4 font-sans",
        skiplink!(id: "skip"),
        form[
            id: "form",
            checkgroup!("Cities", options: names.clone(), value: ["City 0003"], name: "many", page_size: 100, id: "checks"),
            radios!("City", options: names.clone(), value: "City 0003", name: "one", page_size: 100, id: "radios"),
            toggles!(label: "Text style", options: ["Bold", "Italic"], name: "style", id: "toggles"),
        ],
        checkgroup!("Far", options: names.clone(), id: "far"),
        radios!("Far too", options: names.clone(), id: "far-radios"),
        listing!(items: names.clone(), id: "far-list"),
        timeline!(items: events.clone(), id: "far-timeline"),
        facts!(rows: events.clone(), id: "far-facts"),
        timeline!(items: events.clone(), page_size: 100, id: "timeline"),
        div![toc!(items: names.clone(), hrefs: names.iter().map(|name| format!("#{name}")).collect::<Vec<_>>(), page_size: 100, id: "toc")],
        gallery!(images: pictures, id: "gallery"),
        kanban!(lanes: ["Todo", "Done"], cards: cards, id: "board"),
        compare!(plans: ["Pro"], rows: plans, id: "compare"),
        linechart!(values: wave, export, label: "Wave", id: "chart"),
        errors!("There is a problem", items: [["Type your email", "email"]], id: "errors"),
        field!("Email", id: "email", error: "Type your email"),
        button[id: "ready", onclick: move || busy.set(false), "Ready"],
        field!("Slug", id: "slug", loading: busy.get()),
        datatable!(cols: ["Name", "Rank"], rows: Vec::<Vec<String>>::new(), loading: busy.get(), id: "table"),
    ]
}
