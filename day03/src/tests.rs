use super::*;

#[test]
fn test_rectangles() {
    {
        let input = "#...#
.....
.....
.....
#...#";
        let area = Area::new(input);
        assert_eq!(area.count_squares(false), 1);
    }

    {
        let input = ".#..#
.....
.....
.#..#
.....";
        let area = Area::new(input);
        assert_eq!(area.count_squares(false), 1);
    }
    {
        let input = ".....
.....
.##..
.##..
.....";
        let area = Area::new(input);
        assert_eq!(area.count_squares(false), 1);
    }
    {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        let area = Area::new(input);
        assert_eq!(area.count_squares(false), 1);
    }
    {
        let input = "#..#
.##.
.##.
#..#";
        let area = Area::new(input);
        assert_eq!(area.count_squares(false), 2);
    }
    {
        let input = "#...#
.....
..#.#
.....
#.#.#";
        let area = Area::new(input);
        assert_eq!(area.count_squares(false), 2);
    }
    {
        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        let area = Area::new(input);
        assert_eq!(area.count_squares(false), 2);
    }
    {
        let input = ".##..
.##.#
.....
#.##.
..##.";
        let area = Area::new(input);
        assert_eq!(area.count_squares(false), 2);
    }
    {
        let input = "#.#.#
.....
#.#.#
.....
#.#.#
";
        let area = Area::new(input);
        assert_eq!(area.count_squares(false), 5);
    }
    {
        let input = "#####
#####
#####
#####
#####";
        let area = Area::new(input);
        assert_eq!(area.count_squares(false), 30);
    }
}

#[test]
fn test_rotated1() {
    let input = "#...#
.....
.....
.....
#...#";
    let area = Area::new(input);
    assert_eq!(area.count_squares(true), 1);
}
#[test]
fn test_rotated2() {
    let input = ".#...
....#
.....
#....
...#.";
    let area = Area::new(input);
    assert_eq!(area.count_squares(true), 1);
}
#[test]
fn test_rotated3() {
    let input = "..#..
.....
#...#
.....
..#..";
    let area = Area::new(input);
    assert_eq!(area.count_squares(true), 1);
}
#[test]
fn test_rotated4() {
    let input = "....#..
.......
#......
.......
......#
.......
..#....";
    let area = Area::new(input);
    assert_eq!(area.count_squares(true), 1);
}
