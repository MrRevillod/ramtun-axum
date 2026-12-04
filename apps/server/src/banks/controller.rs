use axum::extract::State;

use crate::{
	banks::*,
	courses::CourseId,
	http::{ApiJson, ApiPath, ApiResponse, AppResult, CurrentUser},
	state::AppState,
};

pub async fn list_banks(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath(course_id): ApiPath<CourseId>,
) -> AppResult<ApiResponse> {
	let banks = state
		.banks
		.list_for_course(&current_user, &course_id)
		.await?;

	Ok(ApiResponse::Ok().data(banks))
}

pub async fn get_bank(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath(bank_id): ApiPath<QuestionBankId>,
) -> AppResult<ApiResponse> {
	let bank = state.banks.get_one(&current_user, &bank_id).await?;

	Ok(ApiResponse::Ok().data(bank))
}

pub async fn create_bank(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiJson(input): ApiJson<CreateQuestionBankDto>,
) -> AppResult<ApiResponse> {
	state.banks.create(&current_user, input).await?;

	Ok(ApiResponse::Created().message("Banco de preguntas creado correctamente"))
}

pub async fn update_bank(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath(bank_id): ApiPath<QuestionBankId>,
	ApiJson(input): ApiJson<UpdateQuestionBankDto>,
) -> AppResult<ApiResponse> {
	state.banks.update(&current_user, &bank_id, input).await?;

	Ok(ApiResponse::Ok().message("Banco de preguntas actualizado correctamente"))
}

pub async fn delete_bank(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath(bank_id): ApiPath<QuestionBankId>,
) -> AppResult<ApiResponse> {
	state.banks.soft_delete(&current_user, &bank_id).await?;

	Ok(ApiResponse::Ok().message("Banco de preguntas eliminado correctamente"))
}
