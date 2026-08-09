// Shared literal keeps the behavioral oracle and actual-route pins aligned.
macro_rules! with_branch_count_guard_fixture {
    ($callback:ident) => {
        $callback!(
            r"(?i:quartz)[A-Z]{2}|raven[A-Z]{2}|sable[A-Z]{2}|(?i:tulip)[A-Z]{2}|umber[A-Z]{2}|vivid[A-Z]{2}|(?i:whorl)[A-Z]{2}|xenon[A-Z]{2}|!Q|!R|!S|!T|[A-Z]{20,1024}-(?i:opal)|[0-9]{2,6}-plum|[0-9]{2,6}-reed|[0-9]{2,6}-silt"
        );
    };
}
