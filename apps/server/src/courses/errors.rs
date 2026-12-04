use axum::http::StatusCode;
use thiserror::Error;

#[allow(dead_code)]
#[derive(Debug, Error)]
pub enum CoursesError {
	#[error("Course not found: {0}")]
	NotFound(String),

	#[error("Invalid course ID")]
	InvalidId,

	#[error("Forbidden course access")]
	Forbidden,

	#[error("Only assistant or func members can manage course members")]
	OnlyFuncCanManageMembers,

	#[error("Course code already exists")]
	CodeAlreadyExists,

	#[error("Course member already exists")]
	MemberAlreadyExists,

	#[error("Course member not found")]
	MemberNotFound,

	#[error("Invalid course member role")]
	InvalidMemberRole,

	#[error("Cannot remove last func member")]
	CannotRemoveLastFuncMember,

	#[error("Cannot remove last member")]
	CannotRemoveLastMember,

	#[error("Cannot remove self from course")]
	CannotRemoveSelf,
}

impl CoursesError {
	pub fn status(&self) -> StatusCode {
		match self {
			Self::NotFound(_) | Self::MemberNotFound => StatusCode::NOT_FOUND,
			Self::Forbidden | Self::OnlyFuncCanManageMembers => StatusCode::FORBIDDEN,
			Self::CodeAlreadyExists
			| Self::MemberAlreadyExists
			| Self::CannotRemoveLastFuncMember
			| Self::CannotRemoveLastMember => StatusCode::CONFLICT,
			Self::InvalidId | Self::InvalidMemberRole | Self::CannotRemoveSelf => {
				StatusCode::BAD_REQUEST
			}
		}
	}

	pub fn public_message(&self) -> &'static str {
		match self {
			Self::NotFound(_) => "No se encontró el curso solicitado.",
			Self::InvalidId => "El ID del curso proporcionado no es válido.",
			Self::Forbidden => "No tienes acceso a este curso.",
			Self::OnlyFuncCanManageMembers => {
				"Solo asistentes o docentes del curso pueden gestionar miembros."
			}
			Self::CodeAlreadyExists => "Ya existe un curso con este código.",
			Self::MemberAlreadyExists => "Este usuario ya es miembro de este curso.",
			Self::MemberNotFound => "No se encontró el miembro del curso solicitado.",
			Self::InvalidMemberRole => {
				"Solo usuarios asistentes o docentes pueden ser miembros del curso."
			}
			Self::CannotRemoveLastFuncMember => "No puedes eliminar al último docente de un curso.",
			Self::CannotRemoveLastMember => {
				"No puedes eliminarte a ti mismo si eres el último miembro de un curso. Puedes eliminar el curso."
			}
			Self::CannotRemoveSelf => {
				"No puedes eliminarte a ti mismo del curso. Solicita a un docente que lo haga."
			}
		}
	}
}
