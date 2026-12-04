use std::sync::Arc;

use rand::{RngExt, distr::Alphanumeric};

use crate::{
	http::AppResult,
	quizzes::{QuizError, QuizRepository},
};

const JOIN_CODE_LENGTH: usize = 8;
const JOIN_CODE_MAX_ATTEMPTS: usize = 10;

pub struct QuizCodeGenerator {
	repository: Arc<QuizRepository>,
}

impl QuizCodeGenerator {
	pub fn new(repository: Arc<QuizRepository>) -> Self {
		Self { repository }
	}

	pub async fn generate_unique_join_code(&self) -> AppResult<String> {
		for _ in 0..JOIN_CODE_MAX_ATTEMPTS {
			let join_code = self.generate_join_code_candidate();

			if self.repository.find_by_code(&join_code).await?.is_none() {
				return Ok(join_code);
			}
		}

		Err(QuizError::InvalidCode)?
	}

	fn generate_join_code_candidate(&self) -> String {
		rand::rng()
			.sample_iter(Alphanumeric)
			.take(JOIN_CODE_LENGTH)
			.map(char::from)
			.collect::<String>()
			.to_uppercase()
	}
}
