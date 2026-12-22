// port of: Arc-160.8/arc-core/src/arc/util/Http.java

//! Utility class for making HTTP requests.
//!
//! Port notes:
//! - `HttpURLConnection` is replaced by the blocking `ureq` client (rustls); requests run on the "HTTP" unbounded executor
//!   (`submit`) or on the calling thread (`block`), as in Java.
//! - Callbacks run on the HTTP thread, so they are `Send + Sync` closures (`Arc`), unlike `arc.func` lambdas.
//! - The error handler receives an [`HttpError`]: either the [`HttpStatusException`] of a 4xx/5xx answer (with its status and
//!   response) or any other failure as a [`Throwable`] (Java passes both as `Throwable`, distinguished with `instanceof`).
//! - `HttpURLConnection.setFollowRedirects` is a JVM-wide static in Java; here it applies to the request only.
//!   Like `HttpURLConnection`, responses are not transparently decompressed (no `Accept-Encoding` is sent), and POST content
//!   defaults to `Content-Type: application/x-www-form-urlencoded`.

use std::fmt;
use std::io::Read;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use crate::rt::concurrent::ExecutorService;
use crate::rt::throwable::Throwable;
use crate::struct_::object_map::ObjectMap;
use crate::struct_::seq::Seq;
use crate::util::log::Log;
use crate::util::threads::Threads;

/// `Http.exec`
static EXEC: LazyLock<ExecutorService> = LazyLock::new(|| Threads::unbounded_executor_min(Some("HTTP"), 1));

/// Success callback: `ConsT<HttpResponse, Exception>`.
pub type HttpCallback = Arc<dyn Fn(HttpResponse) -> Result<(), Throwable> + Send + Sync>;
/// Error callback: `Cons<Throwable>`.
pub type HttpErrorHandler = Arc<dyn Fn(HttpError) + Send + Sync>;
/// `InputStream contentStream`, shared between clones of a request and taken when sent.
pub type ContentStream = Arc<std::sync::Mutex<Option<Box<dyn Read + Send>>>>;

pub struct Http;

impl Http {
    /// `request(HttpMethod method, String url)`: a new HttpRequest that must be configured & submitted.
    pub fn request(method: HttpMethod, url: &str) -> HttpRequest {
        HttpRequest::with_method(method).url(url)
    }

    /// `get(String url)`: a new GET HttpRequest that must be configured & submitted.
    pub fn get(url: &str) -> HttpRequest {
        HttpRequest::with_method(HttpMethod::GET).url(url)
    }

    /// `get(String url, ConsT<HttpResponse, Exception> callback)`: creates and submits a HTTP GET request.
    pub fn get_submit(url: &str, callback: impl Fn(HttpResponse) -> Result<(), Throwable> + Send + Sync + 'static) {
        Self::get(url).submit(callback);
    }

    /// `get(String url, ConsT<HttpResponse, Exception> callback, Cons<Throwable> error)`: creates and submits a HTTP GET
    /// request, with an error handler.
    pub fn get_submit_error(
        url: &str,
        callback: impl Fn(HttpResponse) -> Result<(), Throwable> + Send + Sync + 'static,
        error: impl Fn(HttpError) + Send + Sync + 'static,
    ) {
        Self::get(url).error(error).submit(callback);
    }

    /// `post(String url)`: a new POST HttpRequest that must be configured & submitted.
    pub fn post(url: &str) -> HttpRequest {
        Self::post_content(url, None)
    }

    /// `post(String url, ConsT<HttpResponse, Exception> callback)`: creates and submits a HTTP POST request.
    pub fn post_submit(url: &str, callback: impl Fn(HttpResponse) -> Result<(), Throwable> + Send + Sync + 'static) {
        Self::post(url).submit(callback);
    }

    /// `post(String url, String content)`: a new POST HttpRequest that must be configured & submitted.
    pub fn post_content(url: &str, content: Option<&str>) -> HttpRequest {
        let r = HttpRequest::with_method(HttpMethod::POST).url(url);
        match content {
            Some(c) => r.content(c),
            None => r,
        }
    }
}

pub struct HttpResponse {
    status: HttpStatus,
    code: i32,
    headers: Vec<(String, String)>,
    content_length: i64,
    body: Option<Box<dyn Read + Send + Sync>>,
}

impl fmt::Debug for HttpResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HttpResponse({} {})", self.code, self.status)
    }
}

impl HttpResponse {
    fn new(response: ureq::Response) -> Self {
        let code = response.status() as i32;
        let mut headers = Vec::new();
        for name in response.headers_names() {
            for v in response.all(&name) {
                headers.push((name.clone(), v.to_string()));
            }
        }
        let content_length = response.header("Content-Length").and_then(|v| v.trim().parse::<i64>().ok()).unwrap_or(-1);
        HttpResponse { status: HttpStatus::by_code(code), code, headers, content_length, body: Some(response.into_reader()) }
    }

    /// The length of received content in bytes, -1 if unknown.
    pub fn get_content_length(&self) -> i64 {
        self.content_length
    }

    /// Returns the data of the HTTP response as a byte[]. This method may only be called once per response
    /// (later calls return an empty array).
    pub fn get_result(&mut self) -> Vec<u8> {
        let Some(mut input) = self.get_result_as_stream() else { return Vec::new() };
        let mut out = Vec::with_capacity(self.content_length.max(0) as usize);
        match input.read_to_end(&mut out) {
            Ok(_) => out,
            Err(_) => Vec::new(),
        }
    }

    /// Returns the data of the HTTP response as a String (UTF-8). This method may only be called once per response.
    pub fn get_result_as_string(&mut self) -> String {
        let bytes = self.get_result();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// Returns the data of the HTTP response as a stream (taken: a second call returns `None`).
    pub fn get_result_as_stream(&mut self) -> Option<Box<dyn Read + Send + Sync>> {
        self.body.take()
    }

    /// The HttpStatus containing the statusCode of the HTTP response.
    pub fn get_status(&self) -> HttpStatus {
        self.status
    }

    /// The numeric status code (also known for codes without an `HttpStatus` constant).
    pub fn get_status_code(&self) -> i32 {
        self.code
    }

    /// The value of the header with the given name, or `None` if the header is not set (the last value when repeated,
    /// like `getHeaderField`).
    pub fn get_header(&self, name: &str) -> Option<&str> {
        self.headers.iter().rev().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }

    /// Returns a Map of the headers. The keys are Strings that represent the header name. Each values is a List of Strings that
    /// represent the corresponding header values.
    pub fn get_headers(&self) -> ObjectMap<String, Seq<String>> {
        let mut out: ObjectMap<String, Seq<String>> = ObjectMap::new();
        for (k, v) in &self.headers {
            let mut list = out.remove(k).unwrap_or_default();
            list.add(v.clone());
            out.put(k.clone(), list);
        }
        out
    }
}

/// Exception returned when a 4xx or 5xx error is encountered.
#[derive(Debug)]
pub struct HttpStatusException {
    pub message: String,
    /// The 4xx or 5xx error code.
    pub status: HttpStatus,
    /// The response that was sent along with the status code.
    pub response: HttpResponse,
}

impl HttpStatusException {
    pub fn new(message: &str, status: HttpStatus, response: HttpResponse) -> Self {
        HttpStatusException { message: message.to_string(), status, response }
    }
}

/// What the error handler receives.
#[derive(Debug)]
pub enum HttpError {
    Status(HttpStatusException),
    Other(Throwable),
}

impl HttpError {
    /// The Java `Throwable` view (`arc.util.Http$HttpStatusException: message` for status errors).
    pub fn to_throwable(&self) -> Throwable {
        match self {
            HttpError::Status(s) => Throwable::new("arc.util.Http$HttpStatusException", Some(&s.message)),
            HttpError::Other(t) => t.clone(),
        }
    }

    /// `err instanceof HttpStatusException s ? s.status : null`
    pub fn status(&self) -> Option<HttpStatus> {
        match self {
            HttpError::Status(s) => Some(s.status),
            HttpError::Other(_) => None,
        }
    }
}

impl fmt::Display for HttpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.to_throwable(), f)
    }
}

#[derive(Clone)]
pub struct HttpRequest {
    pub method: HttpMethod,
    /// The URL to send this request to.
    pub url: Option<String>,
    pub headers: ObjectMap<String, String>,
    /// The time to wait for the HTTP request to be processed, use 0 to block until it is done. The timeout is used for both
    /// the timeout when establishing TCP connection, and the timeout until the first byte of data is received.
    pub timeout: i32,
    /// The content to be used in the HTTP request: for HTTP GET, the query string; for HTTP POST, the POST data.
    pub content: Option<String>,
    /// The content as a stream to be used for a POST for example, to transmit custom data (taken when sent).
    pub content_stream: Option<ContentStream>,
    /// Sets whether 301 and 302 redirects are followed. By default true.
    pub follow_redirects: bool,
    /// Whether a cross-origin request will include credentials. Default: false
    pub include_credentials: bool,
    /// Handler for 4xx + 5xx errors, as well as exceptions thrown during connection.
    pub error_handler: HttpErrorHandler,
}

impl Default for HttpRequest {
    fn default() -> Self {
        HttpRequest {
            method: HttpMethod::GET,
            url: None,
            headers: ObjectMap::new(),
            timeout: 8000,
            content: None,
            content_stream: None,
            follow_redirects: true,
            include_credentials: false,
            error_handler: Arc::new(|e: HttpError| Log::err_throwable(&e.to_throwable())),
        }
    }
}

impl HttpRequest {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_method(method: HttpMethod) -> Self {
        HttpRequest { method, ..Self::default() }
    }

    pub fn error(mut self, failed: impl Fn(HttpError) + Send + Sync + 'static) -> Self {
        self.error_handler = Arc::new(failed);
        self
    }

    pub fn method(mut self, method: HttpMethod) -> Self {
        self.method = method;
        self
    }

    pub fn url(mut self, url: &str) -> Self {
        self.url = Some(url.to_string());
        self
    }

    pub fn timeout(mut self, timeout: i32) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn redirects(mut self, follow_redirects: bool) -> Self {
        self.follow_redirects = follow_redirects;
        self
    }

    pub fn credentials(mut self, include_credentials: bool) -> Self {
        self.include_credentials = include_credentials;
        self
    }

    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.put(name.to_string(), value.to_string());
        self
    }

    /// `content(String content)`
    pub fn content(mut self, content: &str) -> Self {
        self.content = Some(content.to_string());
        self
    }

    /// `content(InputStream contentStream)`
    pub fn content_stream(mut self, content_stream: impl Read + Send + 'static) -> Self {
        self.content_stream = Some(Arc::new(std::sync::Mutex::new(Some(Box::new(content_stream)))));
        self
    }

    /// Submits this request asynchronously.
    pub fn submit(self, success: impl Fn(HttpResponse) -> Result<(), Throwable> + Send + Sync + 'static) {
        let success: HttpCallback = Arc::new(success);
        EXEC.execute(move || self.block_callback(success));
    }

    /// Blocks until this request is done.
    pub fn block(&self, success: impl Fn(HttpResponse) -> Result<(), Throwable> + Send + Sync + 'static) {
        self.block_callback(Arc::new(success));
    }

    fn block_callback(&self, success: HttpCallback) {
        let Some(base_url) = &self.url else {
            (self.error_handler)(HttpError::Other(Throwable::new(
                "arc.util.ArcRuntimeException",
                Some("can't process a HTTP request without URL set"),
            )));
            return;
        };

        let url = if self.method == HttpMethod::GET {
            let mut query_string = String::new();
            if let Some(value) = &self.content {
                if !value.is_empty() {
                    query_string = format!("?{value}");
                }
            }
            format!("{base_url}{query_string}")
        } else {
            base_url.clone()
        };
        let mut builder = ureq::AgentBuilder::new().redirects(if self.follow_redirects { 20 } else { 0 });
        if self.timeout > 0 {
            let t = Duration::from_millis(self.timeout as u64);
            builder = builder.timeout_connect(t).timeout_read(t);
        }
        let agent = builder.build();
        let mut request = agent.request(self.method.name(), &url);
        request = request.set("Accept", "text/html, image/gif, image/jpeg, */*; q=0.2");

        //set headers
        let mut has_content_type = false;
        for (k, v) in self.headers.entries() {
            has_content_type |= k.eq_ignore_ascii_case("Content-Type");
            request = request.set(k, v);
        }

        //should be enabled to upload data.
        let doing_output = self.method == HttpMethod::POST || self.method == HttpMethod::PUT;

        // Set the content for POST and PUT (GET has the information embedded in the URL)
        let result = if doing_output {
            if self.method == HttpMethod::POST && !has_content_type && (self.content.is_some() || self.content_stream.is_some()) {
                request = request.set("Content-Type", "application/x-www-form-urlencoded");
            }
            if let Some(content) = &self.content {
                request.send_bytes(content.as_bytes())
            } else if let Some(stream) = self.content_stream.as_ref().and_then(|s| s.lock().unwrap().take()) {
                request.send(stream)
            } else {
                request.send_bytes(&[])
            }
        } else {
            request.call()
        };

        match result {
            Ok(response) => {
                let response = HttpResponse::new(response);
                if let Err(e) = success(response) {
                    (self.error_handler)(HttpError::Other(e));
                }
            }
            //4xx or 5xx error
            Err(ureq::Error::Status(code, response)) => {
                let code = code as i32;
                let status = HttpStatus::by_code(code);
                let message = format!("HTTP request failed with error: {code} ({status}, URL = {url})");
                (self.error_handler)(HttpError::Status(HttpStatusException::new(&message, status, HttpResponse::new(response))));
            }
            Err(ureq::Error::Transport(t)) => {
                let class = match t.kind() {
                    ureq::ErrorKind::Dns => "java.net.UnknownHostException",
                    ureq::ErrorKind::ConnectionFailed => "java.net.ConnectException",
                    ureq::ErrorKind::InvalidUrl | ureq::ErrorKind::UnknownScheme => "java.net.MalformedURLException",
                    ureq::ErrorKind::Io if t.to_string().contains("timed out") => "java.net.SocketTimeoutException",
                    _ => "java.io.IOException",
                };
                let message = match t.kind() {
                    ureq::ErrorKind::Dns => url.split("://").last().and_then(|u| u.split(['/', ':', '?']).next()).unwrap_or("").to_string(),
                    _ => t.to_string(),
                };
                (self.error_handler)(HttpError::Other(Throwable::new(class, Some(&message))));
            }
        }
    }
}

crate::java_enum! {
    /// Provides all HTTP methods to use when creating a HttpRequest.
    pub enum HttpMethod {
        GET,
        POST,
        PUT,
        DELETE,
        HEAD,
        CONNECT,
        OPTIONS,
        TRACE,
    }
}

macro_rules! http_statuses {
    ($($name:ident = $code:expr),* $(,)?) => {
        crate::java_enum! {
            /// Defines the status of an HTTP request.
            pub enum HttpStatus { $($name),* }
        }

        impl HttpStatus {
            /// `code`
            pub const fn code(self) -> i32 {
                match self { $(HttpStatus::$name => $code),* }
            }
        }
    };
}

http_statuses! {
    UNKNOWN_STATUS = -1,

    //1xx - informational
    CONTINUE = 100,
    SWITCHING_PROTOCOLS = 101,
    PROCESSING = 102,
    EARLY_HINTS = 103,

    //2xx - success
    OK = 200,
    CREATED = 201,
    ACCEPTED = 202,
    NON_AUTHORITATIVE_INFORMATION = 203,
    NO_CONTENT = 204,
    RESET_CONTENT = 205,
    PARTIAL_CONTENT = 206,
    MULTI_STATUS = 207,
    ALREADY_REPORTED = 208,
    IM_USED = 226,

    //3xx - redirects
    MULTIPLE_CHOICES = 300,
    MOVED_PERMANENTLY = 301,
    MOVED_TEMPORARILY = 302,
    SEE_OTHER = 303,
    NOT_MODIFIED = 304,
    USE_PROXY = 305,
    SWITCH_PROXY = 306,
    TEMPORARY_REDIRECT = 307,
    PERMANENT_REDIRECT = 308,

    //4xx - client error
    BAD_REQUEST = 400,
    UNAUTHORIZED = 401,
    PAYMENT_REQUIRED = 402,
    FORBIDDEN = 403,
    NOT_FOUND = 404,
    METHOD_NOT_ALLOWED = 405,
    NOT_ACCEPTABLE = 406,
    PROXY_AUTHENTICATION_REQUIRED = 407,
    REQUEST_TIMEOUT = 408,
    CONFLICT = 409,
    GONE = 410,
    LENGTH_REQUIRED = 411,
    PRECONDITION_FAILED = 412,
    REQUEST_TOO_LONG = 413,
    REQUEST_URI_TOO_LONG = 414,
    UNSUPPORTED_MEDIA_TYPE = 415,
    REQUESTED_RANGE_NOT_SATISFIABLE = 416,
    EXPECTATION_FAILED = 417,
    IM_A_TEAPOT = 418,
    INSUFFICIENT_SPACE_ON_RESOURCE = 419,
    METHOD_FAILURE = 420,
    MISDIRECTED_REQUEST = 421,
    UNPROCESSABLE_ENTITY = 422,
    LOCKED = 423,
    FAILED_DEPENDENCY = 424,
    TOO_EARLY = 425,
    UPGRADE_REQUIRED = 426,
    PRECONDITION_REQUIRED = 428,
    TOO_MANY_REQUESTS = 429,
    REQUEST_HEADER_FIELDS_TOO_LARGE = 431,
    UNAVAILABLE_FOR_LEGAL_REASONS = 451,

    //5xx - server error
    INTERNAL_SERVER_ERROR = 500,
    NOT_IMPLEMENTED = 501,
    BAD_GATEWAY = 502,
    SERVICE_UNAVAILABLE = 503,
    GATEWAY_TIMEOUT = 504,
    HTTP_VERSION_NOT_SUPPORTED = 505,
    VARIANT_ALSO_NEGOTIATES = 506,
    INSUFFICIENT_STORAGE = 507,
    LOOP_DETECTED = 508,
    NOT_EXTENDED = 510,
    NETWORK_AUTHENTICATION_REQUIRED = 511,
}

impl HttpStatus {
    /// Find an HTTP status enum by code (`UNKNOWN_STATUS` if none).
    pub fn by_code(code: i32) -> HttpStatus {
        HttpStatus::values().iter().copied().find(|s| s.code() == code).unwrap_or(HttpStatus::UNKNOWN_STATUS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::sync::Mutex;

    /// A one-shot local HTTP server returning `answer`, recording the request head.
    fn serve(answer: &'static str) -> (String, Arc<Mutex<String>>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = format!("http://{}", l.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(String::new()));
        let s2 = seen.clone();
        std::thread::spawn(move || {
            let (mut c, _) = l.accept().unwrap();
            let mut r = BufReader::new(c.try_clone().unwrap());
            let mut len = 0usize;
            loop {
                let mut line = String::new();
                r.read_line(&mut line).unwrap();
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    len = v.trim().parse().unwrap();
                }
                s2.lock().unwrap().push_str(&line);
                if line == "\r\n" {
                    break;
                }
            }
            let mut body = vec![0u8; len];
            r.read_exact(&mut body).unwrap();
            s2.lock().unwrap().push_str(&String::from_utf8_lossy(&body));
            c.write_all(answer.as_bytes()).unwrap();
        });
        (addr, seen)
    }

    #[test]
    fn get_post_and_errors() {
        let (url, seen) = serve("HTTP/1.1 200 OK\r\nContent-Length: 5\r\nX-A: 1\r\nX-A: 2\r\n\r\nhello");
        let got = Arc::new(Mutex::new(None));
        let g = got.clone();
        Http::get(&format!("{url}/path")).content("q=1").block(move |mut r| {
            *g.lock().unwrap() = Some((r.get_status(), r.get_header("x-a").map(str::to_string), r.get_content_length(), r.get_result_as_string()));
            Ok(())
        });
        assert_eq!(*got.lock().unwrap(), Some((HttpStatus::OK, Some("2".into()), 5, "hello".into())));
        assert!(seen.lock().unwrap().starts_with("GET /path?q=1 HTTP/1.1"));

        let (url, seen) = serve("HTTP/1.1 404 Not Found\r\nContent-Length: 2\r\n\r\nno");
        let err = Arc::new(Mutex::new(None));
        let e2 = err.clone();
        Http::post_content(&url, Some("data=x")).error(move |e| {
            let msg = e.to_string();
            if let HttpError::Status(mut s) = e {
                *e2.lock().unwrap() = Some((s.status, s.response.get_result_as_string(), msg));
            }
        })
        .block(|_| Ok(()));
        let (st, body, msg) = err.lock().unwrap().take().unwrap();
        assert_eq!((st, body.as_str()), (HttpStatus::NOT_FOUND, "no"));
        assert!(msg.starts_with("arc.util.Http$HttpStatusException: HTTP request failed with error: 404 (NOT_FOUND, URL = http://"));
        let head = seen.lock().unwrap().clone();
        assert!(head.starts_with("POST / HTTP/1.1"));
        assert!(head.to_ascii_lowercase().contains("content-type: application/x-www-form-urlencoded"));
        assert!(head.ends_with("data=x"));

        let err = Arc::new(Mutex::new(String::new()));
        let e3 = err.clone();
        HttpRequest::new().error(move |e| *e3.lock().unwrap() = e.to_string()).block(|_| Ok(()));
        assert_eq!(*err.lock().unwrap(), "arc.util.ArcRuntimeException: can't process a HTTP request without URL set");
        assert_eq!(HttpStatus::by_code(418), HttpStatus::IM_A_TEAPOT);
        assert_eq!(HttpStatus::by_code(999), HttpStatus::UNKNOWN_STATUS);
    }
}
