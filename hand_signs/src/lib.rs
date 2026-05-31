/// The status of a phalanx (finger segment)
#[derive(Clone, Copy, Debug)]
pub enum PhalanxStatus {
    /// Represents a straight phalanx
    Neutral,
    /// Represents a bent phalanx
    Bent,
}

/// Representation of a hand position
#[derive(Clone, Copy, Debug)]
pub struct HandSign {
    pub pinky_mcp: PhalanxStatus,
    pub pinky_pip: PhalanxStatus,
    pub ring_mcp: PhalanxStatus,
    pub ring_pip: PhalanxStatus,
    pub middle_mcp: PhalanxStatus,
    pub middle_pip: PhalanxStatus,
    pub index_mcp: PhalanxStatus,
    pub index_pip: PhalanxStatus,
    pub thumb: PhalanxStatus,
}

impl HandSign {
    /// A hand in a neutral straight position
    pub const fn neutral_position() -> Self {
        HandSign {
            pinky_mcp: PhalanxStatus::Neutral,
            pinky_pip: PhalanxStatus::Neutral,
            ring_mcp: PhalanxStatus::Neutral,
            ring_pip: PhalanxStatus::Neutral,
            middle_mcp: PhalanxStatus::Neutral,
            middle_pip: PhalanxStatus::Neutral,
            index_mcp: PhalanxStatus::Neutral,
            index_pip: PhalanxStatus::Neutral,
            thumb: PhalanxStatus::Neutral,
        }
    }

    /// A hand in a closed fist
    pub const fn closed_position() -> Self {
        HandSign {
            pinky_mcp: PhalanxStatus::Bent,
            pinky_pip: PhalanxStatus::Bent,
            ring_mcp: PhalanxStatus::Bent,
            ring_pip: PhalanxStatus::Bent,
            middle_mcp: PhalanxStatus::Bent,
            middle_pip: PhalanxStatus::Bent,
            index_mcp: PhalanxStatus::Bent,
            index_pip: PhalanxStatus::Bent,
            thumb: PhalanxStatus::Bent,
        }
    }

    /// This hand sign represented as an array of f32
    /// 0.0 means neutral, 1.0 means bent
    pub fn as_bendtime(&self) -> [f32; 9] {
        let phalanx_to_f32 = |phalanx: PhalanxStatus| match phalanx {
            PhalanxStatus::Neutral => 0.0,
            PhalanxStatus::Bent => 1.0,
        };

        let output = [
            phalanx_to_f32(self.pinky_mcp),
            phalanx_to_f32(self.pinky_pip),
            phalanx_to_f32(self.ring_mcp),
            phalanx_to_f32(self.ring_pip),
            phalanx_to_f32(self.middle_mcp),
            phalanx_to_f32(self.middle_pip),
            phalanx_to_f32(self.index_mcp),
            phalanx_to_f32(self.index_pip),
            phalanx_to_f32(self.thumb),
        ];

        output
    }

    /// Return how similiar this handsign is to another handsign (in bendtime form)
    /// 0.0 means it is the opposite sign, 1.0 means it is the same sign
    pub fn similarity_to_bendtime(&self, bendtime: [f32; 9]) -> f32 {
        let a = self.as_bendtime();
        let b = bendtime;

        let mut dot_product = 0.0;
        let mut norm_a = 0.0;
        let mut norm_b = 0.0;

        for i in 0..9 {
            dot_product += a[i] * b[i];
            norm_a += a[i] * a[i];
            norm_b += b[i] * b[i];
        }

        let magnitude = norm_a.sqrt() * norm_b.sqrt();

        if magnitude == 0.0 {
            return 0.5;
        }

        let cosine_similarity = dot_product / magnitude;

        (cosine_similarity + 1.0) / 2.0
    }
}

impl Default for HandSign {
    fn default() -> Self {
        HandSign::neutral_position()
    }
}

/// A peace sign, where the middle and index fingers are straight
/// (and thumb in a neutral position)
pub const PEACE_SIGN: HandSign = HandSign {
    middle_mcp: PhalanxStatus::Neutral,
    middle_pip: PhalanxStatus::Neutral,
    index_mcp: PhalanxStatus::Neutral,
    index_pip: PhalanxStatus::Neutral,
    thumb: PhalanxStatus::Neutral,
    ..HandSign::closed_position()
};

/// A hand sign where the hand is in a neutral straight position,
/// apart from the middle finger which is curled inwards
pub const MIDDLE_BENT: HandSign = HandSign {
    middle_mcp: PhalanxStatus::Bent,
    middle_pip: PhalanxStatus::Bent,
    ..HandSign::neutral_position()
};

/// A rock sign, where every finger is straight apart from the
/// middle and index fingers, which are curled inwards.
pub const ROCK_SIGN: HandSign = HandSign {
    ring_mcp: PhalanxStatus::Bent,
    ring_pip: PhalanxStatus::Bent,
    middle_mcp: PhalanxStatus::Bent,
    middle_pip: PhalanxStatus::Bent,
    ..HandSign::neutral_position()
};
