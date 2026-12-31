use gpui::TestAppContext;
use state::TabId;
use state::actions::PageUpdate;

use crate::sidebar::{search_tabs, tab_overview};
use crate::tests::support::Browser;

const COMMAND: &str = "tabOverview";

fn browser_with_tabs(cx: &mut TestAppContext, titles: &[&str]) -> (Browser, Vec<TabId>) {
    let browser = Browser::open(cx);
    let tabs = titles
        .iter()
        .map(|title| {
            let tab = browser.new_tab(cx, &format!("https://{title}.example/"));
            browser.act(
                cx,
                state::Action::UpdatePage {
                    tab: tab.clone(),
                    update: PageUpdate {
                        title: Some((*title).to_owned()),
                        ..PageUpdate::default()
                    },
                },
            );
            tab
        })
        .collect();
    (browser, tabs)
}

fn shown(browser: &Browser, cx: &mut TestAppContext) -> bool {
    browser.redraw(cx);
    let open = tab_overview::is_open(browser.window.as_str());
    assert_eq!(browser.bounds(cx, "tab-overview").is_some(), open);
    open
}

#[gpui::test]
fn the_command_opens_the_overview_and_closes_it_again(cx: &mut TestAppContext) {
    let (browser, tabs) = browser_with_tabs(cx, &["one", "two"]);
    browser.run(cx, COMMAND);
    assert!(shown(&browser, cx));
    browser.run(cx, COMMAND);
    assert!(!shown(&browser, cx));
    browser.run(cx, COMMAND);
    browser.keys(cx, "escape");
    assert!(!shown(&browser, cx));
    assert_eq!(browser.active(), tabs[1], "looking changes nothing");
}

#[gpui::test]
fn arrows_move_from_the_current_tab_and_return_opens_the_card(cx: &mut TestAppContext) {
    let (browser, tabs) = browser_with_tabs(cx, &["one", "two", "three"]);
    browser.run(cx, COMMAND);
    browser.keys(cx, "left left right");
    browser.keys(cx, "enter");
    assert!(!shown(&browser, cx));
    assert_eq!(browser.active(), tabs[1]);
}

#[gpui::test]
fn typing_keeps_the_tabs_that_hold_every_word(cx: &mut TestAppContext) {
    let (browser, tabs) = browser_with_tabs(cx, &["arc wiki", "arc notes", "wiki"]);
    let key = browser.window.as_str();
    assert_eq!(
        tab_overview::listed(&browser.state(), key, "WIKI arc"),
        [tabs[0].clone()]
    );
    browser.run(cx, COMMAND);
    browser.typed(cx, "notes");
    browser.keys(cx, "enter");
    assert_eq!(browser.active(), tabs[1]);
}

#[gpui::test]
fn return_without_a_match_leaves_the_overview_open(cx: &mut TestAppContext) {
    let (browser, tabs) = browser_with_tabs(cx, &["one", "two"]);
    browser.run(cx, COMMAND);
    browser.typed(cx, "nothing");
    browser.keys(cx, "enter");
    assert!(shown(&browser, cx));
    assert_eq!(browser.active(), tabs[1]);
}

#[gpui::test]
fn a_click_opens_a_card(cx: &mut TestAppContext) {
    let (browser, tabs) = browser_with_tabs(cx, &["one", "two", "three"]);
    let key = browser.window.as_str();
    let at = tab_overview::listed(&browser.state(), key, "")
        .iter()
        .position(|tab| *tab == tabs[0])
        .expect("the tab is listed");
    browser.run(cx, COMMAND);
    assert!(shown(&browser, cx));
    browser.click(cx, Box::leak(format!("tab-overview:{at}").into_boxed_str()));
    assert!(!shown(&browser, cx));
    assert_eq!(browser.active(), tabs[0]);
}

#[gpui::test]
fn the_overview_and_the_tab_search_replace_each_other(cx: &mut TestAppContext) {
    let (browser, _) = browser_with_tabs(cx, &["one", "two"]);
    let key = browser.window.as_str();
    browser.run(cx, COMMAND);
    browser.keys(cx, "cmd-shift-a");
    assert!(!tab_overview::is_open(key));
    assert!(browser.bounds(cx, "search-tabs").is_some());
    browser.run(cx, COMMAND);
    assert!(shown(&browser, cx));
    assert!(browser.bounds(cx, "search-tabs").is_none());
    search_tabs::close(key);
    assert!(!tab_overview::is_open(key), "what closes one closes both");
}
