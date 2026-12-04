use axum::http::StatusCode;
use thiserror::Error;

#[allow(dead_code)]
#[derive(Debug, Error)]
pub enum QuestionBankError {
	#[error("Question bank not found: {0}")]
	NotFound(String),

	#[error("Invalid question bank ID")]
	InvalidId,

	#[error("Forbidden question bank access")]
	Forbidden,

	#[error("Question bank is locked by running quiz")]
	LockedByRunningQuiz,

	#[error("Invalid question count after bank update")]
	InvalidQuestionCountAfterBankUpdate,
}

impl QuestionBankError {
	pub fn status(&self) -> StatusCode {
		match self {
			Self::NotFound(_) => StatusCode::NOT_FOUND,
			Self::Forbidden => StatusCode::FORBIDDEN,
			Self::LockedByRunningQuiz | Self::InvalidQuestionCountAfterBankUpdate => {
				StatusCode::CONFLICT
			}
			Self::InvalidId => StatusCode::BAD_REQUEST,
		}
	}

	pub fn public_message(&self) -> &'static str {
		match self {
			Self::NotFound(_) => "No se encontró el banco de preguntas solicitado.",
			Self::InvalidId => "El ID del banco de preguntas proporcionado no es válido.",
			Self::Forbidden => "No tienes acceso a este banco de preguntas.",
			Self::LockedByRunningQuiz => {
				"Este banco está siendo usado por un quiz en curso y no se puede modificar."
			}
			Self::InvalidQuestionCountAfterBankUpdate => {
				"La versión resultante del banco tiene menos preguntas que las requeridas por el quiz."
			}
		}
	}
}
