use std::path::{Path, PathBuf};

use crate::{ClashRule, FileError, FreeName, ItemPath, TransferStep};

pub struct TransferPlan {
    pub folder: PathBuf,
    pub steps: Vec<TransferStep>,
}

impl TransferPlan {
    pub fn make(
        sources: Vec<ItemPath>,
        folder: PathBuf,
        rule: ClashRule,
    ) -> Result<Self, FileError> {
        sources
            .iter()
            .try_for_each(|source| Self::check_not_inside(source, &folder))?;
        Self::check_clashes(&sources, &folder, rule)?;
        let steps = sources
            .into_iter()
            .filter(|source| Self::wanted(source, &folder, rule))
            .map(|source| Self::step_of(source, &folder, rule))
            .collect();
        Ok(Self { folder, steps })
    }

    fn check_not_inside(source: &ItemPath, folder: &Path) -> Result<(), FileError> {
        match folder.starts_with(source.full()) {
            true => Err(FileError::IntoItself),
            false => Ok(()),
        }
    }

    fn check_clashes(
        sources: &[ItemPath],
        folder: &Path,
        rule: ClashRule,
    ) -> Result<(), FileError> {
        let names: Vec<String> = sources
            .iter()
            .filter(|source| Self::clashes(source, folder))
            .map(|source| source.name.clone())
            .collect();
        Self::refuse_when(rule == ClashRule::Ask && !names.is_empty(), names)
    }

    fn refuse_when(refuse: bool, names: Vec<String>) -> Result<(), FileError> {
        match refuse {
            true => Err(FileError::Clash { names }),
            false => Ok(()),
        }
    }

    fn clashes(source: &ItemPath, folder: &Path) -> bool {
        folder.join(&source.name).symlink_metadata().is_ok()
    }

    fn wanted(source: &ItemPath, folder: &Path, rule: ClashRule) -> bool {
        !(rule == ClashRule::Skip && Self::clashes(source, folder))
    }

    fn step_of(source: ItemPath, folder: &Path, rule: ClashRule) -> TransferStep {
        let clash = Self::clashes(&source, folder);
        TransferStep {
            name: Self::name_for(&source, folder, clash && rule == ClashRule::KeepBoth),
            replaces: clash && rule == ClashRule::Replace,
            source,
        }
    }

    fn name_for(source: &ItemPath, folder: &Path, keep_both: bool) -> String {
        match keep_both {
            true => FreeName::in_folder(folder, &source.name),
            false => source.name.clone(),
        }
    }
}
