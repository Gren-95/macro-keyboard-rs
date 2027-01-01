//! Reads the output reports out of a HID report descriptor.

const LONG_ITEM: u8 = 0xFE;
const ITEM_MASK: u8 = 0xFC;
const OUTPUT: u8 = 0x90;
const REPORT_SIZE: u8 = 0x74;
const REPORT_ID: u8 = 0x84;
const REPORT_COUNT: u8 = 0x94;
const PUSH: u8 = 0xA4;
const POP: u8 = 0xB4;

/// An output report and its payload size, without the report ID byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutputReport {
    pub id: u8,
    pub len: usize,
}

#[derive(Clone, Copy, Default)]
struct Globals {
    size: usize,
    count: usize,
    id: u8,
}

pub fn output_reports(descriptor: &[u8]) -> Vec<OutputReport> {
    let mut bits_by_id: Vec<(u8, usize)> = Vec::new();
    let mut globals = Globals::default();
    let mut stack = Vec::new();
    let mut rest = descriptor;

    while let [prefix, tail @ ..] = rest {
        let len = match (*prefix, tail) {
            (LONG_ITEM, [data_len, ..]) => usize::from(*data_len) + 2,
            _ => [0, 1, 2, 4][usize::from(prefix & 3)],
        };
        let Some((data, next)) = tail.split_at_checked(len) else {
            break;
        };
        rest = next;
        if *prefix == LONG_ITEM {
            continue;
        }

        let value = data
            .iter()
            .rev()
            .fold(0usize, |value, byte| value << 8 | usize::from(*byte));
        match prefix & ITEM_MASK {
            REPORT_SIZE => globals.size = value,
            REPORT_COUNT => globals.count = value,
            REPORT_ID => globals.id = value as u8,
            PUSH => stack.push(globals),
            POP => globals = stack.pop().unwrap_or(globals),
            OUTPUT => {
                let bits = globals.size.saturating_mul(globals.count);
                match bits_by_id.iter_mut().find(|(id, _)| *id == globals.id) {
                    Some((_, total)) => *total = total.saturating_add(bits),
                    None => bits_by_id.push((globals.id, bits)),
                }
            }
            _ => {}
        }
    }

    bits_by_id
        .into_iter()
        .map(|(id, bits)| OutputReport {
            id,
            len: bits.div_ceil(8),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_find_a_vendor_report_with_its_id_and_size() {
        let descriptor = [
            0x06, 0x00, 0xFF, 0x09, 0x01, 0xA1, 0x01, 0x85, 0x03, 0x75, 0x08, 0x95, 0x40, 0x09,
            0x02, 0x81, 0x02, 0x09, 0x02, 0x91, 0x02, 0xC0,
        ];
        assert_eq!(
            output_reports(&descriptor),
            [OutputReport { id: 3, len: 64 }]
        );
    }

    #[test]
    fn should_add_up_the_led_bits_of_a_keyboard() {
        let descriptor = [
            0x95, 0x05, 0x75, 0x01, 0x91, 0x02, 0x95, 0x01, 0x75, 0x03, 0x91, 0x01,
        ];
        assert_eq!(
            output_reports(&descriptor),
            [OutputReport { id: 0, len: 1 }]
        );
    }

    #[test]
    fn should_survive_truncated_and_empty_descriptors() {
        assert_eq!(output_reports(&[]), []);
        assert_eq!(output_reports(&[0x75, 0x08, 0x95]), []);
        assert_eq!(output_reports(&[LONG_ITEM]), []);
        assert_eq!(output_reports(&[LONG_ITEM, 9, 0]), []);
    }
}
