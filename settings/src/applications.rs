//! The installed programs. `platform::applications` finds them.

use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Instant;

use odial::config::fits;

#[derive(Debug, Clone, PartialEq)]
pub struct Application {
    /// For people, in their language if the file has it.
    pub name: String,
    /// What its windows may report as their class. Depending on how the program was built, that
    /// is `StartupWMClass` or the name of the file. After `=` it is the whole name, as in the
    /// configuration, and otherwise perhaps only a part.
    pub classes: Vec<String>,
}

/// A class without the sign for a whole name.
pub fn bare(class: &str) -> &str {
    class.strip_prefix('=').unwrap_or(class)
}

impl Application {
    /// The classes to save. odial looks for them inside of the class of a window, unless they are
    /// whole names. So "Blender" is enough for "blender-5.1", and it also fits the next version.
    pub fn patterns(&self) -> Vec<String> {
        let mut patterns: Vec<String> = Vec::new();
        for class in &self.classes {
            let covers = |pattern: &str, class: &str| {
                let is_no_stricter = !pattern.starts_with('=') || class.starts_with('=');
                is_no_stricter && fits(&pattern.to_lowercase(), &bare(class).to_lowercase(), "")
            };
            if !patterns.iter().any(|pattern| covers(pattern, class)) {
                patterns.retain(|pattern| !covers(class, pattern));
                patterns.push(class.clone());
            }
        }
        patterns
    }
}

/// One entry for all versions and packages of a program. Sorted by name.
pub fn merged(mut applications: Vec<Application>) -> Vec<Application> {
    applications.sort_by_key(|application| application.name.to_lowercase());
    // The name of merged entries can show that another one belongs to them.
    loop {
        let count = applications.len();
        applications = merge(applications);
        if applications.len() == count {
            break;
        }
    }
    applications.sort_by_key(|application| application.name.to_lowercase());
    applications
}

fn merge(applications: Vec<Application>) -> Vec<Application> {
    let mut merged: Vec<Application> = Vec::new();
    for application in applications {
        // Several, if only this one shows that they belong together.
        let (mut same, others): (Vec<_>, _) =
            merged.into_iter().partition(|other| is_same(other, &application));
        merged = others;
        same.push(application);
        merged.extend(same.into_iter().reduce(join));
    }
    merged
}

fn is_same(one: &Application, other: &Application) -> bool {
    let shares_class = || one.classes.iter().any(|class| contains(&other.classes, class));
    one.name == other.name || common_name(&one.name, &other.name).is_some() && shares_class()
}

fn join(mut one: Application, other: Application) -> Application {
    if one.name != other.name
        && let Some(name) = common_name(&one.name, &other.name)
    {
        one.name = name;
    }
    for class in other.classes {
        if !contains(&one.classes, &class) {
            one.classes.push(class);
        }
    }
    one
}

fn contains(classes: &[String], wanted: &str) -> bool {
    classes.iter().any(|class| class.eq_ignore_ascii_case(wanted))
}

/// "Blender" for "Blender 5.1" and "Blender 5.2", and nothing if the first words differ.
fn common_name(one: &str, other: &str) -> Option<String> {
    let others: Vec<_> = other.split_whitespace().collect();
    let words = one.split_whitespace().filter(|word| others.contains(word));
    (one.split_whitespace().next() == others.first().copied())
        .then(|| words.collect::<Vec<_>>().join(" "))
}

/// The program that one of the patterns in the configuration stands for.
pub fn recognise<'a>(
    applications: &'a [Application],
    patterns: &[String],
) -> Option<&'a Application> {
    patterns.iter().find_map(|pattern| {
        let pattern = pattern.to_lowercase();
        let matching = applications.iter().flat_map(|application| {
            application.classes.iter().map(move |class| (class, application))
        });
        let matching = matching
            .filter(|(class, _)| fits(&pattern, &bare(class).to_lowercase(), ""))
            .filter(|_| !pattern.is_empty());
        // The shortest is the closest, and an exact one is the shortest possible.
        let closest = matching.min_by_key(|(class, _)| class.chars().count());
        closest.map(|(_, application)| application)
    })
}

/// Waits for the programs until the deadline. If they take longer, it gives back the receiver, so
/// that the window can open without them.
pub fn in_time(
    programs: Receiver<Vec<Application>>,
    deadline: Instant,
) -> Result<Vec<Application>, Receiver<Vec<Application>>> {
    match programs.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        Ok(found) => Ok(found),
        Err(RecvTimeoutError::Timeout) => Err(programs),
        // Nobody looks for them any more.
        Err(RecvTimeoutError::Disconnected) => Ok(Vec::new()),
    }
}
