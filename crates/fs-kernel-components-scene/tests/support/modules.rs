//! Pattern: Test Double (Fake) – a module link that answers at once: one board with one piece.

use std::cell::RefCell;

use fs_interfaces::module::{Applied, Page, PageQuery, Value};
use fs_interfaces::object::{Command, Dispatch, Node, Reply, TreeAsk};

#[derive(Default)]
pub struct FakeModules {
    pub asked: RefCell<Vec<TreeAsk>>,
    pub sent: RefCell<Vec<Command>>,
}

fn piece() -> Node {
    let mut piece = Node::new("Piece", "e2");
    piece.values.push(Value::new("name", "Pawn"));
    piece
}

impl Dispatch for FakeModules {
    fn send(&self, command: Command) -> Reply<'_, Applied> {
        self.sent.borrow_mut().push(command);
        Box::pin(async {
            let mut done = Applied::default();
            done.record = "e2".into();
            Ok(done)
        })
    }

    fn page<'a>(&'a self, _: &'a str, _: PageQuery) -> Reply<'a, Page> {
        unreachable!("the scene block reads no pages")
    }

    fn tree(&self, ask: TreeAsk) -> Reply<'_, Node> {
        let node = if ask.root == "e2" {
            piece()
        } else {
            let mut board = Node::new("Board", "board-1");
            board.children.push(piece());
            board
        };
        self.asked.borrow_mut().push(ask);
        Box::pin(async { Ok(node) })
    }
}
