use axum::{body::Body, http::{Response, StatusCode}, response::IntoResponse};

#[derive(Debug)]
pub enum AppError {
    Database(sqlx::Error),
    NotFound(String),
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Database(err)
    }
}

// Inside src/routes/error.rs

impl IntoResponse for AppError {
    fn into_response(self) -> Response<Body> {
        
        match self {
            AppError::Database(db_err) => {
                eprintln!("Database error occurred: {:?}", db_err); // Log details securely internally
                if let sqlx::Error::Database(postgres_err) = db_err {
                    if postgres_err.code() == Some("23505".into()) {
                        return (StatusCode::CONFLICT, "An item with this name already exists".to_string()).into_response()
                    }
                }
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error occurred".to_string()).into_response()
            }
            AppError::NotFound(msg) => {
                (StatusCode::NOT_FOUND, msg).into_response()
            }
        }
    }
}