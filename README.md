# Axum Taskr

Simple task management API built with Axum Rust.

> [!WARNING]
> This project is still under active development.

## Workspace

| Crate            | Description                                                    |
| ---------------- | -------------------------------------------------------------- |
| `taskr_app`      | Place for use cases                                            |
| `taskr_db`       | Place for db connectors                                        |
| `taskr_domain`   | Place for domain models, repository traits, and external ports |
| `taskr_http`     | Place for the axum handlers, dtos, and orchestrators           |
| `taskr_security` | Place for the external security libraries                      |
| `taskr_server`   | Place for orchestrating all the modules                        |

## License

Licensed under either of

- MIT License ([LICENSE-MIT](LICENSE-MIT))
- Apache License 2.0 ([LICENSE-APACHE](LICENSE-APACHE))

at your option.
