// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/Animation.java

//! An Animation stores a list of objects representing an animated sequence, e.g. for running or jumping. Each
//! object in the Animation is called a key frame, and multiple key frames make up the animation.
//!
//! The animation's type is the class representing a frame of animation. For example, a typical 2D animation could be made
//! up of `TextureRegion` objects.
//! @author mzechner

use crate::math::mathf::Mathf;
use crate::struct_::seq::Seq;

crate::java_enum! {
    /// Defines possible playback modes for an `Animation`.
    pub enum PlayMode {
        normal,
        reversed,
        r#loop,
        loopReversed,
        loopPingPong,
        loopRandom,
    }
}

#[derive(Clone, Debug)]
pub struct Animation<T> {
    /// Length must not be modified without updating `animationDuration`. See `setKeyFrames(T[])`.
    key_frames: Vec<T>,
    frame_duration: f32,
    animation_duration: f32,
    last_frame_number: i32,
    last_state_time: f32,
    play_mode: PlayMode,
}

impl<T: Clone> Animation<T> {
    /// Constructor, storing the frame duration and key frames.
    /// @param frameDuration the time between frames in seconds.
    /// @param keyFrames the objects representing the frames.
    pub fn new_seq(frame_duration: f32, key_frames: &Seq<T>) -> Self {
        Self::new(frame_duration, key_frames.items.clone())
    }

    /// Constructor, storing the frame duration and key frames.
    /// @param frameDuration the time between frames in seconds.
    /// @param keyFrames the objects representing the frames.
    pub fn new_seq_mode(frame_duration: f32, key_frames: &Seq<T>, play_mode: PlayMode) -> Self {
        let mut a = Self::new_seq(frame_duration, key_frames);
        a.set_play_mode(play_mode);
        a
    }

    /// Constructor, storing the frame duration and key frames.
    /// @param frameDuration the time between frames in seconds.
    /// @param keyFrames the objects representing the frames.
    pub fn new(frame_duration: f32, key_frames: Vec<T>) -> Self {
        let mut a = Animation {
            key_frames: Vec::new(),
            frame_duration,
            animation_duration: 0.0,
            last_frame_number: 0,
            last_state_time: 0.0,
            play_mode: PlayMode::normal,
        };
        a.set_key_frames(key_frames);
        a
    }

    /// Returns a frame based on the so called state time. This is the amount of seconds an object has spent in the
    /// state this Animation instance represents, e.g. running, jumping and so on. The mode specifies whether the animation is
    /// looping or not.
    /// @param stateTime the time spent in the state represented by this animation.
    /// @param looping whether the animation is looping or not.
    /// @return the frame of animation for the given state time.
    pub fn get_key_frame_looping(&mut self, state_time: f32, looping: bool) -> &T {
        // we set the play mode by overriding the previous mode based on looping
        // parameter value
        let old_play_mode = self.play_mode;
        let pm = self.play_mode;
        if looping && (pm == PlayMode::normal || pm == PlayMode::reversed) {
            self.play_mode = if pm == PlayMode::normal { PlayMode::r#loop } else { PlayMode::loopReversed };
        } else if !looping && !(pm == PlayMode::normal || pm == PlayMode::reversed) {
            self.play_mode = if pm == PlayMode::loopReversed { PlayMode::reversed } else { PlayMode::r#loop };
        }

        let frame = self.get_key_frame_index(state_time);
        self.play_mode = old_play_mode;
        &self.key_frames[frame as usize]
    }

    /// Returns a frame based on the so called state time. This is the amount of seconds an object has spent in the
    /// state this Animation instance represents, e.g. running, jumping and so on using the mode specified by
    /// `setPlayMode(PlayMode)` method.
    /// @return the frame of animation for the given state time.
    pub fn get_key_frame(&mut self, state_time: f32) -> &T {
        let frame_number = self.get_key_frame_index(state_time);
        &self.key_frames[frame_number as usize]
    }

    /// Returns the current frame number.
    /// @return current frame number
    pub fn get_key_frame_index(&mut self, state_time: f32) -> i32 {
        let len = self.key_frames.len() as i32;
        if len == 1 {
            return 0;
        }

        let mut frame_number = (state_time / self.frame_duration) as i32;
        match self.play_mode {
            PlayMode::normal => frame_number = (len - 1).min(frame_number),
            PlayMode::r#loop => frame_number %= len,
            PlayMode::loopPingPong => {
                frame_number %= (len * 2) - 2;
                if frame_number >= len {
                    frame_number = len - 2 - (frame_number - len);
                }
            }
            PlayMode::loopRandom => {
                let last_frame_number = (self.last_state_time / self.frame_duration) as i32;
                if last_frame_number != frame_number {
                    frame_number = Mathf::random_int(len - 1);
                } else {
                    frame_number = self.last_frame_number;
                }
            }
            PlayMode::reversed => frame_number = (len - frame_number - 1).max(0),
            PlayMode::loopReversed => {
                frame_number %= len;
                frame_number = len - frame_number - 1;
            }
        }

        self.last_frame_number = frame_number;
        self.last_state_time = state_time;

        frame_number
    }

    /// Returns the keyframes[] array where all the frames of the animation are stored.
    /// @return The keyframes[] field. This array is an Object[] if the animation was instantiated with the Seq constructor.
    pub fn get_key_frames(&self) -> &[T] {
        &self.key_frames
    }

    pub fn set_key_frames(&mut self, key_frames: Vec<T>) {
        self.animation_duration = key_frames.len() as f32 * self.frame_duration;
        self.key_frames = key_frames;
    }

    /// Returns the animation play mode.
    pub fn get_play_mode(&self) -> PlayMode {
        self.play_mode
    }

    /// Sets the animation play mode.
    /// @param playMode The animation `PlayMode` to use.
    pub fn set_play_mode(&mut self, play_mode: PlayMode) {
        self.play_mode = play_mode;
    }

    /// Whether the animation would be finished if played without looping (PlayMode#NORMAL), given the state time.
    /// @return whether the animation is finished.
    pub fn is_animation_finished(&self, state_time: f32) -> bool {
        let frame_number = (state_time / self.frame_duration) as i32;
        self.key_frames.len() as i32 - 1 < frame_number
    }

    /// @return the duration of a frame in seconds
    pub fn get_frame_duration(&self) -> f32 {
        self.frame_duration
    }

    /// Sets duration a frame will be displayed.
    /// @param frameDuration in seconds
    pub fn set_frame_duration(&mut self, frame_duration: f32) {
        self.frame_duration = frame_duration;
        self.animation_duration = self.key_frames.len() as f32 * frame_duration;
    }

    /// @return the duration of the entire animation, number of frames times frame duration, in seconds
    pub fn get_animation_duration(&self) -> f32 {
        self.animation_duration
    }
}
