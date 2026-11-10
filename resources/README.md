# Resources

Notes from the sources we use, one file per part of the talk. Every fact links to its source.
Keep the notes short and simple, since everything here has to be explained on stage.

| File | For | Slides |
|---|---|---|
| [history.md](history.md) | timeline, what Tokio is, who uses it | 2 |
| [alternatives.md](alternatives.md) | other runtimes, async vs threads | 2-4, 23 |
| [basics.md](basics.md) | install, futures, runtime, tasks, timers, blocking (Andreas) | 3-12 |
| [networking.md](networking.md) | TCP, channels, `select!`, shutdown, chat design (Konstantinos) | 13-22 |

Older material is in `reference/` (course template, course page, the "too many web servers" notes).

## Bibliography (slide 25)

1. Tokio tutorial. https://tokio.rs/tokio/tutorial
2. Tokio API docs. https://docs.rs/tokio
3. Tokio source and README. https://github.com/tokio-rs/tokio
4. Tokio blog: 0.1, 0.2, 0.3 and 1.0 announcements. https://tokio.rs/blog
5. Tokio graceful shutdown guide. https://tokio.rs/tokio/topics/shutdown
6. Tokio chat example. https://github.com/tokio-rs/tokio/blob/master/examples/chat.rs
7. Rust blog, "Async-await on stable Rust!", 2019. https://blog.rust-lang.org/2019/11/07/Async-await-stable/
8. Asynchronous Programming in Rust (async book). https://rust-lang.github.io/async-book/
9. I. Ahmed, "Learning Async Rust With Entirely Too Many Web Servers", 2023.
   https://ibraheem.ca/posts/too-many-web-servers/
10. Tokio (software), Wikipedia. https://en.wikipedia.org/wiki/Tokio_(software)
11. mio. https://github.com/tokio-rs/mio
12. smol and async-std READMEs. https://github.com/smol-rs/smol, https://github.com/async-rs/async-std
