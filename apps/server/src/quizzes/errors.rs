use axum::http::StatusCode;
use thiserror::Error;

use crate::{banks::QuestionId, quizzes::QuizId};

#[allow(dead_code)]
#[derive(Debug, Error)]
pub enum QuizError {
	#[error("Quiz not found: {0}")]
	NotFound(QuizId),

	#[error("Invalid quiz ID")]
	InvalidId,

	#[error("Invalid quiz join code")]
	InvalidCode,

	#[error("Forbidden quiz access")]
	Forbidden,

	#[error("Only the owner can manage collaborators")]
	OnlyOwnerCanManageCollaborators,

	#[error("Collaborator already exists")]
	CollaboratorAlreadyExists,

	#[error("Collaborator not found")]
	CollaboratorNotFound,

	#[error("Invalid collaborator role")]
	InvalidCollaboratorRole,

	#[error("Quiz is closed")]
	Closed,

	#[error("Quiz is not closed")]
	NotClosed,

	#[error("Quiz results not published")]
	ResultsNotPublished,

	#[error("Quiz has attempts and is locked")]
	LockedForAttempts,

	#[error("Invalid quiz mode")]
	InvalidQuizMode,

	#[error("Invalid start time")]
	InvalidStartTime,

	#[error("Invalid question count")]
	InvalidQuestionCount,

	#[error("Banks are not valid for course")]
	InvalidBanksForCourse,

	#[error("One or more questions are invalid: {0}")]
	QuestionNotFound(QuestionId),
}

impl QuizError {
	pub fn status(&self) -> StatusCode {
		match self {
			Self::NotFound(_) | Self::CollaboratorNotFound => StatusCode::NOT_FOUND,
			Self::Forbidden | Self::OnlyOwnerCanManageCollaborators => StatusCode::FORBIDDEN,
			Self::CollaboratorAlreadyExists
			| Self::Closed
			| Self::NotClosed
			| Self::ResultsNotPublished
			| Self::LockedForAttempts => StatusCode::CONFLICT,
			Self::InvalidId
			| Self::InvalidCode
			| Self::InvalidCollaboratorRole
			| Self::InvalidQuizMode
			| Self::InvalidStartTime
			| Self::InvalidQuestionCount
			| Self::InvalidBanksForCourse
			| Self::QuestionNotFound(_) => StatusCode::BAD_REQUEST,
		}
	}

	pub fn public_message(&self) -> &'static str {
		match self {
			Self::NotFound(_) => "No se encontró el quiz solicitado.",
			Self::InvalidId => "El ID del quiz proporcionado no es válido.",
			Self::InvalidCode => "El código de acceso del quiz no es válido.",
			Self::Forbidden => "No tienes acceso a este quiz.",
			Self::OnlyOwnerCanManageCollaborators => {
				"Solo el dueño del quiz puede gestionar colaboradores."
			}
			Self::CollaboratorAlreadyExists => "El colaborador ya está registrado en este quiz.",
			Self::CollaboratorNotFound => "No se encontró el colaborador para este quiz.",
			Self::InvalidCollaboratorRole => {
				"Solo asistentes y docentes pueden ser colaboradores del quiz."
			}
			Self::Closed => "Este quiz está cerrado y ya no acepta intentos.",
			Self::NotClosed => "Debes cerrar el quiz antes de publicar resultados.",
			Self::ResultsNotPublished => "Los resultados del quiz aún no están publicados.",
			Self::LockedForAttempts => {
				"Este quiz ya tiene intentos o resultados publicados: solo puedes cambiar su título y si se pueden revisar los resultados más de una vez."
			}
			Self::InvalidQuizMode => "El modo de quiz proporcionado no es válido.",
			Self::InvalidStartTime => "La fecha de inicio proporcionada no es válida.",
			Self::InvalidQuestionCount => {
				"La cantidad de preguntas no puede superar el total disponible en el banco."
			}
			Self::InvalidBanksForCourse => {
				"Uno o más bancos no son válidos para el curso seleccionado."
			}
			Self::QuestionNotFound(_) => "Una o más preguntas no son válidas.",
		}
	}
}
