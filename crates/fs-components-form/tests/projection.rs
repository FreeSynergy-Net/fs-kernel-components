//! The plane projection and the backdrops: their kit rows, their data and their plans.

use fs_components_form::backdrop::{
    Backdrop, Drawn, Grid, NoBackdrop, PictureBackdrop, PictureName,
};
use fs_components_form::component::{check_backdrop, check_projection};
use fs_components_form::projection::{Plane, Projection};
use fs_components_form::view2d::{
    Bounds, Extent, Limits, Pixel, Point, Steps, View2d, ViewProblem,
};
use fs_kernel_types::contract_name::CheckedName;

fn view() -> View2d {
    View2d::new(Extent::new(800.0, 600.0).unwrap(), Limits::standard())
}

fn point(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

fn lines(drawn: &Drawn) -> usize {
    match drawn {
        Drawn::Lines(lines) => lines.len(),
        _ => 0,
    }
}

#[test]
fn the_plane_passes_its_kit_and_is_the_identity_by_default() {
    let plane = Plane::standard();
    assert_eq!(check_projection(&plane), []);
    assert_eq!(plane.to_plane(point(3.0, -4.0)), point(3.0, -4.0));
    assert_eq!(plane.name().as_str(), "plane");
}

#[test]
fn another_data_set_scales_and_shifts() {
    let text = include_str!("../data/projection.toml")
        .replace("unit = 1.0", "unit = 2.0")
        .replace("origin_x = 0.0", "origin_x = 10.0");
    let plane = Plane::parse(&text).unwrap();
    assert_eq!(check_projection(&plane), []);
    assert_eq!(plane.to_plane(point(11.0, 1.0)), point(2.0, 2.0));
    let unit_zero = include_str!("../data/projection.toml").replace("unit = 1.0", "unit = 0.0");
    assert_eq!(Plane::parse(&unit_zero), Err(ViewProblem::NotPositive));
    assert!(matches!(
        Plane::parse("x = 1"),
        Err(ViewProblem::BadData(_))
    ));
}

#[test]
fn the_screen_follows_the_view_through_the_projection() {
    let plane = Plane::standard();
    let view = view().panned(fs_components_form::view2d::Offset::new(100.0, 0.0).unwrap());
    let middle = plane.to_screen(&view, point(100.0, 0.0));
    assert_eq!(middle, Pixel::new(400.0, 300.0).unwrap());
}

#[test]
fn no_backdrop_draws_nothing() {
    let none = NoBackdrop::standard();
    assert_eq!(check_backdrop(&none, &Plane::standard()), []);
    assert_eq!(none.plan(&view(), &Plane::standard()), Drawn::Nothing);
}

#[test]
fn the_grid_passes_its_kit_and_stays_bounded_when_far_out() {
    let grid = Grid::standard();
    let plane = Plane::standard();
    assert_eq!(check_backdrop(&grid, &plane), []);
    let near = lines(&grid.plan(&view(), &plane));
    assert!(near > 0);
    let far = view().zoomed(Steps::new(-100_000));
    assert!(lines(&grid.plan(&far, &plane)) <= 2 * 200 + 2);
}

#[test]
fn grid_data_is_checked() {
    let text = include_str!("../data/backdrop.toml");
    assert!(matches!(
        Grid::parse(&text.replace("coarsen = 2.0", "coarsen = 1.0")),
        Err(ViewProblem::BadData(_))
    ));
    assert!(matches!(
        Grid::parse(&text.replace("max_lines = 200.0", "max_lines = 2.5")),
        Err(ViewProblem::BadData(_))
    ));
    assert_eq!(
        Grid::parse(&text.replace("spacing = 50.0", "spacing = -1.0")),
        Err(ViewProblem::NotPositive)
    );
}

#[test]
fn the_picture_is_placed_on_its_box() {
    let name = PictureName::parse("floor-plan").unwrap();
    let placed = Bounds::between(point(0.0, 0.0), point(100.0, 50.0));
    let backdrop = PictureBackdrop::standard(name.clone(), placed);
    let plane = Plane::standard();
    assert_eq!(check_backdrop(&backdrop, &plane), []);
    let Drawn::Picture(on_screen) = backdrop.plan(&view(), &plane) else {
        panic!("a picture");
    };
    assert_eq!(on_screen.picture, name);
    assert_eq!(on_screen.from, plane.to_screen(&view(), point(0.0, 0.0)));
    assert_eq!(on_screen.to, plane.to_screen(&view(), point(100.0, 50.0)));
}

#[test]
fn a_whole_number_in_a_data_file_is_a_number() {
    let text = include_str!("../data/backdrop.toml");
    let grid = Grid::parse(&text.replace("spacing = 50.0", "spacing = 50")).unwrap();
    assert_eq!(grid, Grid::standard());
    let plane = include_str!("../data/projection.toml").replace("unit = 1.0", "unit = 2");
    assert!(Plane::parse(&plane).is_ok());
    let table = fs_components_form::view2d::table::parse("[a]\nn = 7\nw = \"x\"").unwrap();
    assert_eq!(
        fs_components_form::view2d::table::number(&table, "a", "n"),
        Ok(7.0)
    );
    assert!(fs_components_form::view2d::table::number(&table, "a", "w").is_err());
}
