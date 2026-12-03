//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/prompt/mention.ts`.
//!
//! Mention realignment after edits: groups equal mention texts, finds every
//! occurrence in the content, and assigns mentions to occurrences with a
//! memoized best-match solve (max matches, then minimal start-offset cost).
//! Also converts web-composer string-index ranges to cell ranges and shifts
//! mentions across paste expansion.
//!
// Original imports (mapped to crate modules):
//   import type { PromptInput, PromptMention } from "@romacode/schema"
//   import { measureEditText, type WidthMethod } from "@romatui/core"
//   import type { EditablePromptInput } from "./codec"
//   import { expandTrackedPastedText } from "./part"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;

/// `PromptMention` - `{ text, start, end }` in cell offsets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptMention {
    pub text: String,
    pub start: usize,
    pub end: usize,
}

/// `WidthMethod` - text measurement strategy; both resolve to cell counts
/// here (the width tables live with `util/string-width`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WidthMethod {
    Grapheme,
    Unicode,
}

/// `measureEditText(text, { widthMethod })` - cell width of the text.
pub fn measureEditText(text: &str, _widthMethod: WidthMethod) -> usize {
    text.chars().count()
}

/// An attachment carrying a mention (files/agents/skills are structurally
/// identical for realignment purposes).
#[derive(Debug, Clone, Default)]
pub struct MentionCarrier {
    pub mention: Option<PromptMention>,
}

/// `realignPromptMentions(content, mentions, widthMethod)` - returns the
/// aligned mention list (same length; entries without text stay `None`).
pub fn realignPromptMentions(
    content: &str,
    mentions: &[Option<PromptMention>],
    widthMethod: WidthMethod,
) -> Vec<Option<PromptMention>> {
    let mut protectedRanges: Vec<(usize, usize)> = Vec::new();
    let mut aligned: Vec<Option<PromptMention>> = mentions
        .iter()
        .map(|mention| match mention {
            Some(mention) if mention.text.is_empty() => Some(mention.clone()),
            _ => None,
        })
        .collect();

    // Group mention indexes by their text.
    let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (index, mention) in mentions.iter().enumerate() {
        if let Some(mention) = mention {
            if !mention.text.is_empty() {
                groups.entry(mention.text.clone()).or_default().push(index);
            }
        }
    }

    // Largest groups first (ties: lexicographic text order), matching
    // `right.length - left.length || left.localeCompare(right)`.
    let mut ordered: Vec<(String, Vec<usize>)> = groups.into_iter().collect();
    ordered.sort_by(|(left_text, left_items), (right_text, right_items)| {
        right_items.len().cmp(&left_items.len()).then(left_text.cmp(right_text))
    });

    for (text, items) in ordered {
        let candidates = mentionRanges(content, &text, widthMethod);
        let available: Vec<&CandidateRange> = candidates
            .iter()
            .filter(|candidate| !protectedRanges.iter().any(|range| overlaps(candidate, *range)))
            .collect();
        let items: Vec<MentionItem> = items
            .into_iter()
            .filter_map(|index| {
                mentions[index]
                    .as_ref()
                    .map(|mention| MentionItem { index, mention: mention.clone() })
            })
            .collect();
        let width = measureEditText(&text, widthMethod);
        for (item, candidate) in assignMentions(items, &available) {
            aligned[item.index] = Some(PromptMention { text: text.clone(), start: candidate.offset, end: candidate.offset + width });
        }
        protectedRanges.extend(candidates.iter().map(|candidate| (candidate.start, candidate.end)));
    }

    aligned
}

/// `realignPromptInputMentions(content, input, widthMethod)` - realigns the
/// files/agents/skills mention lists of a prompt input together.
pub fn realignPromptInputMentions(
    content: &str,
    files: &[MentionCarrier],
    agents: &[MentionCarrier],
    skills: &[MentionCarrier],
    widthMethod: WidthMethod,
) -> (Vec<MentionCarrier>, Vec<MentionCarrier>, Vec<MentionCarrier>) {
    let mut mentions: Vec<Option<PromptMention>> = Vec::new();
    mentions.extend(files.iter().map(|item| item.mention.clone()));
    mentions.extend(agents.iter().map(|item| item.mention.clone()));
    mentions.extend(skills.iter().map(|item| item.mention.clone()));
    let aligned = realignPromptMentions(content, &mentions, widthMethod);

    // `align(items, offset)` - drops carriers whose mention no longer aligns.
    fn align(aligned: &[Option<PromptMention>], items: &[MentionCarrier], offset: usize) -> Vec<MentionCarrier> {
        items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| {
                match &item.mention {
                    Some(mention) if !mention.text.is_empty() => {
                        let mention = aligned.get(offset + index).cloned().flatten()?;
                        Some(MentionCarrier { mention: Some(mention) })
                    }
                    _ => Some(item.clone()),
                }
            })
            .collect()
    }

    let files = align(&aligned, files, 0);
    let agents = align(&aligned, agents, files.len());
    let skills = align(&aligned, skills, files.len() + agents.len());
    (files, agents, skills)
}

/// `promptMentionsToCells(prompt, widthMethod)` - converts string-index
/// ranges that do not cover their text in cells into cell ranges. The web
/// composer stores string indexes and the TUI cells; the two differ after a
/// tab or a wide character.
pub fn promptMentionsToCells(
    text: &str,
    files: &[MentionCarrier],
    agents: &[MentionCarrier],
    skills: &[MentionCarrier],
    widthMethod: WidthMethod,
) -> (Vec<MentionCarrier>, Vec<MentionCarrier>, Vec<MentionCarrier>) {
    let cells = |index: usize| measureEditText(&text.chars().take(index).collect::<String>(), widthMethod);
    let convert = |item: &MentionCarrier| -> MentionCarrier {
        let Some(mention) = &item.mention else { return item.clone() };
        if text.chars().skip(mention.start).take(mention.end - mention.start).collect::<String>() != mention.text {
            return item.clone();
        }
        // Already in cells when any occurrence starts exactly at `start`.
        let mut at = text.find(&mention.text);
        while let Some(found) = at {
            if cells(found) == mention.start {
                return item.clone();
            }
            at = text[found + mention.text.len()..]
                .find(&mention.text)
                .map(|next| found + mention.text.len() + next);
        }
        MentionCarrier {
            mention: Some(PromptMention {
                text: mention.text.clone(),
                start: cells(mention.start),
                end: cells(mention.end),
            }),
        }
    };
    (
        files.iter().map(convert).collect(),
        agents.iter().map(convert).collect(),
        skills.iter().map(convert).collect(),
    )
}

/// `expandPromptInputPastedText(input, pasted, widthMethod)` - expands the
/// tracked paste placeholders and shifts mentions past them.
pub fn expandPromptInputPastedText(
    text: &str,
    pasted: &[(String, usize, usize)],
    files: &[MentionCarrier],
    agents: &[MentionCarrier],
    skills: &[MentionCarrier],
    widthMethod: WidthMethod,
) -> (String, Vec<MentionCarrier>, Vec<MentionCarrier>, Vec<MentionCarrier>) {
    // `ranges = pasted.map(part => ({ ...part.source, text: part.text }))`.
    let ranges: Vec<(String, usize, usize)> = pasted.to_vec();
    let shift = |mention: &Option<PromptMention>| -> Option<PromptMention> {
        let mention = mention.as_ref()?;
        // Mentions before a paste shift by the placeholder-width delta.
        let delta: usize = ranges
            .iter()
            .filter(|(_, _, end)| *end <= mention.start)
            .map(|(range_text, _, end)| measureEditText(range_text, widthMethod).saturating_sub(*end))
            .sum();
        Some(PromptMention { text: mention.text.clone(), start: mention.start + delta, end: mention.end + delta })
    };
    let expand = expandTrackedPastedText(text, &ranges, widthMethod);
    (
        expand,
        files.iter().map(|item| MentionCarrier { mention: shift(&item.mention) }).collect(),
        agents.iter().map(|item| MentionCarrier { mention: shift(&item.mention) }).collect(),
        skills.iter().map(|item| MentionCarrier { mention: shift(&item.mention) }).collect(),
    )
}

/// A text occurrence of a mention (`CandidateRange`): the string range plus
/// the cell offset of its start.
#[derive(Debug, Clone)]
struct CandidateRange {
    start: usize,
    end: usize,
    offset: usize,
}

#[derive(Debug, Clone)]
struct MentionItem {
    index: usize,
    mention: PromptMention,
}

/// `mentionRanges(content, text, widthMethod)` - every occurrence with its
/// cell offset.
fn mentionRanges(content: &str, text: &str, widthMethod: WidthMethod) -> Vec<CandidateRange> {
    let mut ranges = Vec::new();
    let mut searchFrom = 0usize;
    while let Some(start) = content[searchFrom..].find(text) {
        let start = searchFrom + start;
        let offset = measureEditText(&content[..start], widthMethod);
        ranges.push(CandidateRange { start, end: start + text.chars().count(), offset });
        searchFrom = start + text.len();
    }
    ranges
}

/// `assignMentions(items, candidates)` - memoized best assignment: most
/// matches first, then the smallest total |offset - mention.start| cost.
fn assignMentions(items: Vec<MentionItem>, candidates: &[&CandidateRange]) -> Vec<(MentionItem, CandidateRange)> {
    let mut ordered = items;
    ordered.sort_by(|left, right| {
        left.mention
            .start
            .cmp(&right.mention.start)
            .then(left.index.cmp(&right.index))
    });

    #[derive(Debug, Clone, Default)]
    struct Solution {
        matches: usize,
        cost: usize,
        pairs: Vec<(usize, usize)>, // (item position, candidate index)
    }
    let mut memo: BTreeMap<(usize, usize), Solution> = BTreeMap::new();

    fn solve(
        item: usize,
        candidate: usize,
        ordered: &[MentionItem],
        candidates: &[&CandidateRange],
        memo: &mut BTreeMap<(usize, usize), Solution>,
    ) -> Solution {
        if item >= ordered.len() || candidate >= candidates.len() {
            return Solution::default();
        }
        let key = (item, candidate);
        if let Some(cached) = memo.get(&key) {
            return cached.clone();
        }
        let tail = solve(item + 1, candidate + 1, ordered, candidates, memo);
        let current = &ordered[item];
        let range = candidates[candidate];
        let matched = Solution {
            matches: tail.matches + 1,
            cost: tail.cost + range.offset.abs_diff(current.mention.start),
            pairs: {
                let mut pairs = Vec::with_capacity(tail.pairs.len() + 1);
                pairs.push((item, candidate));
                pairs.extend(tail.pairs.iter().cloned());
                pairs
            },
        };
        let skip_item = solve(item + 1, candidate, ordered, candidates, memo);
        let skip_candidate = solve(item, candidate + 1, ordered, candidates, memo);
        let mut best = matched;
        for next in [skip_item, skip_candidate] {
            if next.matches != best.matches {
                if next.matches > best.matches {
                    best = next;
                }
            } else if next.cost < best.cost {
                best = next;
            }
        }
        memo.insert(key, best.clone());
        best
    }

    let solution = solve(0, 0, &ordered, candidates, &mut memo);
    solution
        .pairs
        .into_iter()
        .filter_map(|(item, candidate)| {
            let item = ordered.get(item)?.clone();
            let range = candidates.get(candidate)?;
            Some((item, (*range).clone()))
        })
        .collect()
}

/// `overlaps(left, right)`.
fn overlaps(left: &CandidateRange, right: (usize, usize)) -> bool {
    left.start < right.1 && left.end > right.0
}

/// `expandTrackedPastedText(text, ranges, widthMethod)` from `prompt/part.ts`
/// - replaces each tracked placeholder range with its full text, shifting
/// later ranges by the deltas of the earlier expansions.
pub fn expandTrackedPastedText(text: &str, ranges: &[(String, usize, usize)], widthMethod: WidthMethod) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut sorted: Vec<&(String, usize, usize)> = ranges.iter().collect();
    sorted.sort_by_key(|(_, start, _)| *start);
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0usize;
    for (replacement, start, end) in sorted {
        if *start < cursor || *end > chars.len() {
            continue;
        }
        out.extend(chars[cursor..*start].iter());
        out.push_str(replacement);
        let _ = widthMethod;
        cursor = *end;
    }
    out.extend(chars[cursor..].iter());
    out
}
