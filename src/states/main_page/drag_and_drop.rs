use crate::states::main_page::selected_entity::SelectedEntity;

/// Representation of drag and drop data.
/// Contains 2 Entites - Source and Targed and flag `is_final` - means we made drop action and now can move data in structures
#[derive(Debug, Clone)]
pub struct DnDEntity {
    pub dragged: SelectedEntity,
    pub dropped: SelectedEntity,
    pub is_final: bool,
}

impl DnDEntity {
    pub fn new() -> Self {
        Self {
            dragged: SelectedEntity::new(),
            dropped: SelectedEntity::new(),
            is_final: false,
        }
    }

    /// marking that DnD finalized and we can perform real data move
    pub fn finalize(&mut self) {
        self.is_final = true
    }

    /// cleaning all DnD data
    pub fn clear(&mut self) {
        self.dragged.unselect_collection();
        self.dragged.unselect_request();
        self.dropped.unselect_collection();
        self.dropped.unselect_request();
        self.is_final = false;
    }

    /// setting drag Entity
    pub fn set_dragged(&mut self, collection_idx: Option<usize>, request_idx: Option<usize>) {
        self.dragged.collection_idx = collection_idx;
        self.dragged.request_idx = request_idx;
    }

    /// setting Drop entity
    /// returns bool flag means - drop target is changed from prev
    pub fn set_dropped(
        &mut self,
        collection_idx: Option<usize>,
        request_idx: Option<usize>,
    ) -> bool {
        let is_changed = if self.dropped.collection_idx != collection_idx
            || self.dropped.request_idx != request_idx
        {
            true
        } else {
            false
        };
        self.dropped.collection_idx = collection_idx;
        self.dropped.request_idx = request_idx;
        is_changed
    }

    /// checking if we currently draggin Entity
    pub fn is_dragged(&self) -> bool {
        self.dragged.is_selected() && !self.is_final
    }

    /// checking if move need to be perform
    pub fn is_move_needed(&self) -> bool {
        if !self.is_final {
            return false;
        }

        let drop_request_idx = self.dropped.request_idx;
        let drop_collection_idx = self.dropped.collection_idx;

        let drag_request_idx = self.dragged.request_idx;
        let drag_collection_idx = self.dragged.collection_idx;

        // Move from on it self
        if drop_request_idx == drag_request_idx && drop_collection_idx == drag_collection_idx {
            return false;
        };

        // Move from Collection to Root Collection (before Collection)
        if drop_collection_idx == drag_collection_idx
            && drop_request_idx.is_none()
            && drag_request_idx.is_some()
        {
            return true;
        }
        // Move from Collection to Root Collection
        if drop_collection_idx != drag_collection_idx {
            return true;
        }

        // Move from Root to Collection
        if drop_collection_idx.is_some() & drag_collection_idx.is_none() {
            return true;
        }

        // Move inside same Collection on Next Entity
        if drop_collection_idx.is_some()
            && drag_collection_idx.is_some()
            && drop_collection_idx == drag_collection_idx
            && drop_request_idx.is_some()
            && drag_request_idx.is_some()
        {
            let drop_request_idx = drop_request_idx.unwrap();
            let drag_request_idx = drag_request_idx.unwrap();
            if drop_request_idx == drag_request_idx + 1 {
                return false;
            } else {
                return true;
            }
        }

        // move on Root Level
        // Getting Target Entity index in root level
        let drop_request_idx = if drop_request_idx.is_some() && drop_collection_idx.is_none() {
            drop_request_idx.unwrap()
        } else if drop_request_idx.is_none() && drop_collection_idx.is_some() {
            drop_collection_idx.unwrap()
        } else {
            return false;
        };

        // Getting Dragged Entity index in root level
        let drag_request_idx = if drag_request_idx.is_some() && drag_collection_idx.is_none() {
            drag_request_idx.unwrap()
        } else if drag_request_idx.is_none() && drag_collection_idx.is_some() {
            drag_collection_idx.unwrap()
        } else {
            return false;
        };
        // If Dragged Entity dropped over NEXT Entity - dont do anything
        if drop_request_idx == drag_request_idx + 1 {
            return false;
        }

        return true;
    }

    pub fn is_drop_entity(
        &self,
        collection_idx: Option<usize>,
        request_idx: Option<usize>,
    ) -> bool {
        if self.dropped.collection_idx == collection_idx && self.dropped.request_idx == request_idx
        {
            return true;
        }
        false
    }

    pub fn is_finalized(&self) -> bool {
        self.is_final
    }
}
