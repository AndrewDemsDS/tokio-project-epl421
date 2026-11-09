# EPL421 project requirements

Source: course email from Prof. D. Zeinalipour (EPL421, 2026). Contact for submissions:
Pavlos Antoniou (antoniou.pavlos@ucy.ac.cy).

## Assignment

- Group G5: Andreas Demosthenous, Konstantinos Theofilou (confirmed on the course
  presentations page, 2026 list).
- Topic #4, "Tokio: Asynchronous Systems Programming in Rust".
- Topic scope from the email: async/await, futures, tasks, asynchronous networking. Suggested
  demo: a TCP chat server that serves many clients. The email says the listed examples are
  indicative and can be swapped for an equivalent application.

## Deadlines

| Item | Date | Status |
|---|---|---|
| Group names + 3 ranked topic choices | 16/10/2026 | done (assigned G5) |
| Presentation + code delivery | last week of lectures | date not given in the email, confirm |

## Presentation (PowerPoint, .pptx)

The deck must cover these sections (the email does not fix an order):

- [ ] Introduction and history
- [ ] Purpose and key capabilities
- [ ] Advantages and disadvantages
- [ ] Installation instructions
- [ ] Code examples
- [ ] Practical application (live demo)
- [ ] Conclusions
- [ ] Bibliography

Emphasis: practical use on Linux/UNIX and a live demo of a working program.

## Code delivery

- [ ] Source code of the demo application
- [ ] Build and run instructions
- [ ] A shell script that installs and runs everything
- [ ] All code packed in one zip

## Reference material (in `reference/`)

- `template-2023b-G2.pptx`: the suggested template (2023b G2, "The Rust Programming Language").
  24 slides, Greek text, numbered slides. Layout it follows:
  1. Title (topic, members, semester)
  2. History
  3. Advantages
  4. Disadvantages
  5. Installation (rustup one-liner)
  6. Hello world with compile/run commands
  7-18. Worked examples (`stat(1)` clone, SMTP client), code split over several slides,
     plus a slide of real terminal output
  19-22. General observations, standard library gaps, comparison with C, error handling
  23. Conclusions
  24. Bibliography (URLs)
- `too-many-web-servers.md`: notes on Ibraheem Ahmed's async Rust article (blocking to epoll
  to futures to Tokio), for the history, pros/cons and comparison slides.
- `presentations.html`: snapshot of
  https://www.cs.ucy.ac.cy/~dzeina/courses/epl421/presentations.html (past groups, our listing).

Downloading from the course server: its TLS setup omits the intermediate certificate, so plain
`curl` fails verification. Fetch the HARICA GEANT TLS R1 intermediate (from the cert's AIA URL)
and pass it with `--cacert`, which keeps verification on.
