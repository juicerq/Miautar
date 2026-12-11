export const version = "0.2.0"
export const generation = 2
export const styles = ["glow", "sticker", "ink", "clay", "pixel"] as const
export const backgrounds = ["none", "square", "rounded", "circle"] as const
export const expressions = ["idle", "happy", "sad", "angry", "surprised", "wink", "sleepy", "love", "smug", "shy", "blep", "dizzy"] as const
export const traits = {
  "hue": [],
  "fur": ["midnight", "charcoal", "cocoa", "ginger", "cream", "silver", "snow", "lilac"],
  "pattern": ["solid", "tabby", "tiger", "spots", "tuxedo", "blaze", "patch", "points"],
  "pattern.side": [],
  "head": ["classic", "round", "square", "wedge", "loaf", "egg", "diamond", "octagon", "trapezoid"],
  "ears": ["pointy", "soft"],
  "ear.height": [],
  "ear.spread": [],
  "cheek.width": [],
  "chin": [],
  "head.scale": [],
  "eyes": ["oval", "round", "pupil", "iris", "bean"],
  "eye.size": [],
  "eye.gap": [],
  "eye.y": [],
  "eye.lean": [],
  "iris": ["gold", "green", "amber", "blue"],
  "iris.odd": ["yes", "no"],
  "nose": ["triangle", "heart", "round", "button"],
  "mouth": ["none", "cat", "smile"],
  "whiskers": ["yes", "no"],
  "blush": ["yes", "no"],
  "blink.period": [],
  "blink.delay": [],
} as const
