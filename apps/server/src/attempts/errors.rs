use axum::http::StatusCode;
use thiserror::Error;

use crate::{attempts::AttemptId, banks::QuestionId};

#[allow(dead_code)]
#[derive(Debug, Error)]
pub enum AttemptError {
	#[error("Quiz has not started yet")]
	QuizNotStarted,

	#[error("Quiz has already ended")]
	QuizEnded,

	#[error("User has already attempted this quiz")]
	AlreadyAttempted,

	#[error("Attempt not found")]
	NotFound(AttemptId),

	#[error("User is not authorized to perform this action")]
	Forbidden,

	#[error("Attempt has expired")]
	Expired,

	#[error("Attempt has already been submitted")]
	AlreadySubmitted,

	#[error("Question does not belong to attempt: {0}")]
	QuestionNotInAttempt(QuestionId),

	#[error("Results are not available yet")]
	ResultsNotAvailable,

	#[error("Invalid answer index")]
	InvalidAnswerIndex,

	#[error("Certainty level is required for certainty quizzes")]
	CertaintyLevelRequired,

	#[error("Certainty level is not allowed for traditional quizzes")]
	CertaintyLevelNotAllowed,

	#[error("Attempt not found for quiz")]
	NotFoundForQuiz,

	#[error("Attempt has not been submitted yet")]
	NotSubmitted,

	#[error("No active attempts for quiz")]
	NoActiveAttempts,

	#[error("Results have already been viewed for this attempt")]
	ResultsAlreadyViewed,
}

impl AttemptError {
	pub fn status(&self) -> StatusCode {
		match self {
			Self::NotFound(_) | Self::NotFoundForQuiz => StatusCode::NOT_FOUND,
			Self::QuizNotStarted
			| Self::QuizEnded
			| Self::AlreadyAttempted
			| Self::Forbidden
			| Self::Expired
			| Self::AlreadySubmitted
			| Self::ResultsNotAvailable
			| Self::ResultsAlreadyViewed => StatusCode::FORBIDDEN,
			Self::NotSubmitted | Self::NoActiveAttempts => StatusCode::CONFLICT,
			Self::QuestionNotInAttempt(_)
			| Self::InvalidAnswerIndex
			| Self::CertaintyLevelRequired
			| Self::CertaintyLevelNotAllowed => StatusCode::BAD_REQUEST,
		}
	}

	pub fn public_message(&self) -> &'static str {
		match self {
			Self::QuizNotStarted => "El quiz no ha comenzado aún",
			Self::QuizEnded => "El quiz ha finalizado",
			Self::AlreadyAttempted => {
				"Ya tienes un intento registrado para este quiz. Solo se permite un intento por quiz."
			}
			Self::NotFound(_) => "Intento no encontrado",
			Self::Forbidden => "No estás autorizado para realizar esta acción",
			Self::Expired => "El intento ha expirado",
			Self::AlreadySubmitted => "El intento ya ha sido enviado",
			Self::QuestionNotInAttempt(_) => "La pregunta no pertenece a este intento",
			Self::ResultsNotAvailable => "Los resultados aun no estan disponibles",
			Self::InvalidAnswerIndex => "El indice de respuesta no es valido para la pregunta",
			Self::CertaintyLevelRequired => "El nivel de certeza es obligatorio para este quiz",
			Self::CertaintyLevelNotAllowed => "El nivel de certeza no aplica para este quiz",
			Self::NotFoundForQuiz => "No existe intento para este quiz",
			Self::NotSubmitted => "El estudiante aun no ha enviado este intento",
			Self::NoActiveAttempts => "No tienes intentos en este quiz",
			Self::ResultsAlreadyViewed => {
				"Ya viste los resultados de este intento. Solo puedes ver los resultados una vez"
			}
		}
	}
}
