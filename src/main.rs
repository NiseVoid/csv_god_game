mod csv;
use csv::{CsvPlugin, CsvRecord};

use bevy::{
    feathers::{
        FeathersPlugins,
        controls::{ButtonProps, button},
        dark_theme::create_dark_theme,
        theme::UiTheme,
    },
    prelude::*,
    render::view::Hdr,
    ui_widgets::{Activate, observe},
};
use serde::Deserialize;

fn main() {
    let mut app = App::new();

    app.add_plugins((
        DefaultPlugins,
        FeathersPlugins,
        CsvPlugin::<Item>::new("items.csv"),
        CsvPlugin::<Recipe>::new("recipes.csv"),
    ))
    .insert_resource(UiTheme(create_dark_theme()))
    .add_systems(Startup, setup)
    .add_systems(Update, show_items)
    .add_observer(add_item)
    .run();
}

#[derive(Asset, TypePath, Deserialize)]
struct Item {
    id: String,
    name: String,
    #[allow(unused)]
    icon: String,
}

impl CsvRecord for Item {
    fn label(&self) -> String {
        self.id.clone()
    }
}

#[derive(Asset, TypePath, Deserialize)]
struct Recipe {
    in1: String,
    in2: String,
    output: String,
}

impl CsvRecord for Recipe {
    fn label(&self) -> String {
        format!("{}+{}={}", self.in1, self.in2, self.output)
    }
}

#[derive(Resource, Deref, DerefMut)]
struct UnlockedItems(Vec<Handle<Item>>);

#[derive(Event)]
struct AddItem(Handle<Item>);

fn add_item(
    trigger: On<AddItem>,
    mut selected: Local<Option<Handle<Item>>>,
    recipes: Res<Assets<Recipe>>,
    mut items: ResMut<Assets<Item>>,
    mut unlocked: ResMut<UnlockedItems>,
    mut button_text: Single<&mut Text, With<SelectedItemText<1>>>,
) {
    let adding = items.get(&trigger.0).unwrap();

    if let Some(ref s) = *selected {
        let a = &items.get(s).unwrap().id;
        let b = &adding.id;

        for (_, recipe) in recipes.iter() {
            if (recipe.in1 == *a && recipe.in2 == *b) || (recipe.in1 == *b && recipe.in2 == *a) {
                let Some(output_handle) = items
                    .iter()
                    .find(|(_, i)| i.id == recipe.output)
                    .map(|(id, _)| id)
                else {
                    warn!("recipe with unknown output! {}", recipe.output);
                    return;
                };

                let output_handle = items.get_strong_handle(output_handle).unwrap();
                if !unlocked.contains(&output_handle) {
                    unlocked.push(output_handle.clone());
                }
                break;
            }
        }
        *selected = None;
        button_text.clear();
        return;
    }

    *selected = Some(trigger.0.clone());
    ***button_text += &adding.name;
}

const TITLE: &str = "Silly god game";
const SUB_TITLE: &str = "You are a silly god, you combine things to make sillier things";

#[derive(Component)]
struct SelectedItemText<const N: u8>;

#[derive(Component)]
struct ItemList;

fn setup(mut commands: Commands, loader: Res<AssetServer>) {
    let bevy_handle = loader.load("items.csv#bevy");
    let text_handle = loader.load("items.csv#text");
    commands.insert_resource(UnlockedItems(vec![bevy_handle, text_handle]));

    commands.spawn((Camera2d, Hdr));

    commands.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            width: percent(100.),
            height: percent(100.),
            padding: UiRect::all(px(10.)),
            ..default()
        },
        children![
            (Text::new(TITLE), TextFont::from_font_size(30.)),
            (Text::new(SUB_TITLE), TextFont::from_font_size(15.)),
            (
                Node {
                    margin: UiRect::top(px(20.)),
                    padding: UiRect::all(px(10.)),
                    column_gap: px(10.),
                    ..default()
                },
                children![
                    button(
                        ButtonProps::default(),
                        (),
                        Spawn((
                            Text::new(""),
                            TextFont::from_font_size(16.),
                            SelectedItemText::<1>
                        )),
                    ),
                    button(
                        ButtonProps::default(),
                        (),
                        Spawn((
                            Text::new(""),
                            TextFont::from_font_size(16.),
                            SelectedItemText::<2>
                        )),
                    ),
                ],
            ),
            (
                Node {
                    padding: UiRect::all(px(10.)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(10.),
                    width: percent(100.),
                    ..default()
                },
                children![
                    (Text::new("Add item:")),
                    (
                        Node {
                            display: Display::Grid,
                            grid_template_columns: vec![
                                GridTrack::flex(1.),
                                GridTrack::flex(1.),
                                GridTrack::flex(1.),
                                GridTrack::flex(1.),
                                GridTrack::flex(1.),
                            ],
                            row_gap: px(5.),
                            column_gap: px(5.),
                            width: percent(100.),
                            height: percent(100.),
                            ..default()
                        },
                        ItemList,
                    )
                ]
            ),
        ],
    ));
}

#[derive(Component)]
struct ItemHandle(Handle<Item>);

fn show_items(
    mut commands: Commands,
    mut event: MessageReader<AssetEvent<Item>>,
    unlocked: Res<UnlockedItems>,
    items: Res<Assets<Item>>,
    item_list: Single<Entity, With<ItemList>>,
) {
    if event.is_empty() && !unlocked.is_changed() {
        return;
    }
    _ = event.read().last();

    commands.entity(*item_list).despawn_children();

    for id in unlocked.iter() {
        let Some(item) = items.get(id) else {
            continue;
        };
        let name = &item.name;
        commands.spawn((
            button(
                default(),
                (),
                Spawn((Text::new(name), TextFont::from_font_size(14.))),
            ),
            ChildOf(*item_list),
            ItemHandle(id.clone()),
            observe(
                |activate: On<Activate>,
                 ids: Query<&ItemHandle>,
                 mut commands: Commands|
                 -> Result {
                    let id = ids.get(activate.entity)?;
                    commands.trigger(AddItem(id.0.clone()));
                    Ok(())
                },
            ),
        ));
    }
}
