use crate::app::SharedAppAction;
use crate::config::ReductMask;
use windows_reactor::*;

pub fn view(mask: ReductMask, on_action: &Callback<SharedAppAction>) -> View {
    let mut m1 = mask;
    m1.working_set = !m1.working_set;
    let mut m2 = mask;
    m2.system_file_cache = !m2.system_file_cache;
    let mut m3 = mask;
    m3.standby_priority0_list = !m3.standby_priority0_list;
    let mut m4 = mask;
    m4.standby_list = !m4.standby_list;
    let mut m5 = mask;
    m5.modified_list = !m5.modified_list;
    let mut m6 = mask;
    m6.combine_memory_lists = !m6.combine_memory_lists;
    let mut m7 = mask;
    m7.registry_cache = !m7.registry_cache;
    let mut m8 = mask;
    m8.modified_file_cache = !m8.modified_file_cache;

    let row = |title: &str, desc: &str, checked: bool, next_mask: ReductMask| -> View {
        let cb = on_action.clone();
        StackPanel::new()
            .spacing(2.0)
            .children((
                CheckBox::new()
                    .content(title)
                    .is_checked(checked)
                    .on_click(move || cb.call(SharedAppAction::SetMask(next_mask))),
                TextBlock::new()
                    .text(desc)
                    .font_size(11.0)
                    .margin(Thickness::new(28.0, 0.0, 0.0, 4.0))
                    .text_wrapping(TextWrapping::Wrap),
            ))
            .into()
    };

    StackPanel::new()
        .spacing(6.0)
        .children((
            TextBlock::new()
                .text("Memory Cleaning Regions")
                .font_size(15.0),
            row(
                "Working Set",
                "Removes pages from process working sets (MemoryEmptyWorkingSets).",
                mask.working_set,
                m1,
            ),
            row(
                "System File Cache",
                "Trims the OS file system working set cache.",
                mask.system_file_cache,
                m2,
            ),
            row(
                "Standby List (without priority)",
                "Purges low-priority (Priority 0) standby pages safely.",
                mask.standby_priority0_list,
                m3,
            ),
            row(
                "Standby List",
                "Purges all standby pages. May momentarily re-read cached files from disk.",
                mask.standby_list,
                m4,
            ),
            row(
                "Modified Page List",
                "Flushes modified pages to the page file / backing store.",
                mask.modified_list,
                m5,
            ),
            row(
                "Combine Memory Lists (Windows 10+)",
                "Deduplicates identical physical memory pages across processes.",
                mask.combine_memory_lists,
                m6,
            ),
            row(
                "Registry Cache (Windows 8.1+)",
                "Flushes cached registry hives via SystemRegistryReconciliationInformation.",
                mask.registry_cache,
                m7,
            ),
            row(
                "Modified File Cache",
                "Flushes dirty file system buffers across fixed local volumes.",
                mask.modified_file_cache,
                m8,
            ),
        ))
        .into()
}