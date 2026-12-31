//! The guided screen: the pages of a run, drawn onto a frame of any size.

mod call;
mod canvas;
mod chrome;
mod draw_page;
mod item;
mod manner;
mod marks;
mod page;
mod page_details;
mod page_keys;
mod page_list;
mod page_window;
mod shared;
mod small;
mod stands;
mod view;
mod work;
mod wrapped;

pub use call::Call;
pub use canvas::Canvas;
pub use draw_page::draw_page;
pub use item::Item;
pub use manner::Manner;
pub use marks::Marks;
pub use page::Page;
pub use stands::Stands;
pub use view::View;
pub use work::Work;
