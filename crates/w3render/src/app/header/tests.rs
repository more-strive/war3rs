use super::*;
use w3formats::fdf::layout::HeaderBarLayout;

#[test]
fn supplied_geometry_and_order_reach_button_nodes() {
    let definition = HeaderBarLayout {
        size: [0.4, 0.03],
        button_size: [0.07, 0.025],
        first_button_offset: [0.006, -0.004],
        buttons: vec![
            "UpperButtonBarChatButton".into(),
            "UpperButtonBarQuestsButton".into(),
        ],
    };
    let mut world = World::new();
    spawn(&mut world.commands(), Some(&definition));
    world.flush();
    let (root, children) = world
        .query_filtered::<(&Node, &Children), With<HeaderBar>>()
        .single(&world)
        .unwrap();
    assert_eq!(root.width, layout::x(0.4));
    assert_eq!(root.height, layout::y(0.03));
    assert_eq!(children.len(), 2);
    for (index, label) in ["Chat (F12)", "Quests (F9)"].iter().enumerate() {
        let button = world.entity(children[index]);
        let node = button.get::<Node>().unwrap();
        assert_eq!(node.width, layout::x(0.07));
        assert_eq!(node.height, layout::y(0.025));
        assert_eq!(node.top, layout::y(0.004));
        assert_eq!(
            node.margin.left,
            layout::x(if index == 0 { 0.006 } else { 0.0 })
        );
        let text = button.get::<Children>().unwrap()[0];
        assert_eq!(world.get::<Text>(text).unwrap().0, *label);
    }
}
