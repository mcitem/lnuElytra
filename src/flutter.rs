use delegate::delegate;

pub struct FClient(crate::Client);

pub struct FError {
    pub error: String,
    pub kind: FErrorKind,
}

pub enum FErrorKind {
    LoginFailed,
    NotyetStarted,
    JxbNotFound,
    Missing,
    Rsa,
    Reqwest,
    UrlParseError,
    Base64Decode,
    CookieError,
    #[cfg(feature = "converter")]
    ConverterError,
}

impl From<crate::Error> for FError {
    fn from(e: crate::Error) -> Self {
        Self {
            error: format!("{e:?}"),
            kind: match e {
                crate::Error::LoginFailed => FErrorKind::LoginFailed,
                crate::Error::NotyetStarted => FErrorKind::NotyetStarted,
                crate::Error::JxbNotFound(_) => FErrorKind::JxbNotFound,
                crate::Error::Missing(_) => FErrorKind::Missing,
                crate::Error::Rsa(_) => FErrorKind::Rsa,
                crate::Error::Reqwest(_) => FErrorKind::Reqwest,
                crate::Error::UrlParseError(_) => FErrorKind::UrlParseError,
                crate::Error::Base64Decode(_) => FErrorKind::Base64Decode,
                crate::Error::CookieError(_) => FErrorKind::CookieError,
                #[cfg(feature = "converter")]
                crate::Error::ConverterError(_) => FErrorKind::ConverterError,
            },
        }
    }
}

impl FClient {
    /// flutter_rust_bridge:sync
    pub fn new() -> Self {
        Self(crate::Client::new())
    }

    pub fn new_with_base(backend: &str) -> Result<Self, FError> {
        let backend: Result<_, FError> = url::Url::parse(backend)
            .map_err(crate::Error::UrlParseError)
            .map_err(Into::into);

        Ok(Self(crate::Client::new_with_base(backend?)))
    }

    delegate! {
        #[expr($.map_err(Into::into))]
        to self.0 {
            pub async fn login(&mut self, username: &str, password: &str) -> Result<String, FError>;
            pub async fn check_login(&self) -> Result<String, FError>;
            pub async fn init(&mut self) -> Result<(), FError>;
            pub async fn fetch_courses(&self, q: &str) -> Result<crate::Course, FError>;
            pub async fn select_course(&self, course_id: &str, course_do_id: &str) -> Result<crate::SelectCourseResponse, FError>;
            pub async fn select_course_jk(&self, course: &crate::Course, course_do_id: &str) -> Result<crate::SelectCourseResponse, FError>;
            pub async fn ver(&self) -> Result<Option<String>, FError>;
        }
    }

    pub async fn try_select_0(
        &self,
        course: &crate::Course,
    ) -> Result<crate::SelectCourseResponse, FError> {
        course.try_select_0(&self.0).await.map_err(Into::into)
    }

    pub async fn try_select_by_time(
        &self,
        course: &crate::Course,
        q: &str,
    ) -> Result<crate::SelectCourseResponse, FError> {
        course
            .try_select_by_time(&self.0, q)
            .await
            .map_err(Into::into)
    }

    #[cfg(feature = "reqwest_cookie_store")]
    delegate! {
        to self.0 {
            #[expr($.map_err(Into::into))]
            pub fn insert_cookie(&self, cookie: &str) -> Result<(), FError>;
            #[expr($.map_err(Into::into))]
            pub fn insert_cookies(&self, cookies: &str) -> Result<(), FError>;
            pub fn clear_cookie(&self);
        }
    }
}
