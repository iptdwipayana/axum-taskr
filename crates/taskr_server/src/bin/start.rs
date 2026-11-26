fn main() {
    taskr_app::run();
    taskr_db::run();
    taskr_domain::run();
    taskr_http::run();
    taskr_security::run();
    taskr_server::run();
}
