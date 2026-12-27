use otttter_components_check::cases::CASES;

pub fn page() -> Node {
    let awake = state(false);
    effect((), move || awake.set(true));
    main![
        class: "mx-auto grid max-w-5xl gap-10 bg-white p-4 font-sans text-stone-900 dark:bg-stone-950 dark:text-white", data-awake: awake.get().to_string(),
        CASES.iter().map(|case| section![data-case: case.slug, class: "min-w-0", (case.view)()]).collect::<Vec<Node>>(),
    ]
}
