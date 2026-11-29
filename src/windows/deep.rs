use super::{EventRule, Report, last_error, tr};
use std::{ffi::OsString, fs::OpenOptions, os::windows::{ffi::OsStringExt, fs::OpenOptionsExt, io::AsRawHandle}, ptr};
use windows_sys::Win32::{
    Foundation::{ERROR_INVALID_DATA, ERROR_INSUFFICIENT_BUFFER},
    Storage::FileSystem::{FILE_SHARE_READ, FILE_SHARE_WRITE, GetVolumePathNameW, GetVolumeNameForVolumeMountPointW},
    System::{SystemInformation::GetSystemWindowsDirectoryW, IO::DeviceIoControl, Ioctl::{FSCTL_IS_VOLUME_DIRTY, VOLUME_IS_DIRTY}},
};

// These records are available in every scan, including Free's quick scan.
pub(super) const HEALTH_EVENTS: &[EventRule] = &[
    EventRule { id: "storage.ntfs_structure", title: tr("NTFS structural errors","Erreurs de structure NTFS"), log: "System",provider: "Ntfs",event_id:55,threshold:1,impact:tr("Windows recorded a file-system structure error on a volume.","Windows a consigné une erreur de structure du système de fichiers d’un volume."),action:tr("Identify the volume and check its latest backup and subsequent verification results.","Identifier le volume puis contrôler la sauvegarde et les vérifications ultérieures.") },
    EventRule { id: "hardware.whea_uncorrected", title: tr("Uncorrected hardware errors","Erreurs matérielles non corrigées"), log: "System",provider: "Microsoft-Windows-WHEA-Logger",event_id:18,threshold:1,impact:tr("Windows recorded a hardware error that could interrupt the affected session.","Windows a consigné une erreur matérielle susceptible d’interrompre la session concernée."),action:tr("Review the WHEA record with the device manufacturer or a technician.","Examiner l’enregistrement WHEA avec le fabricant du matériel ou un technicien.") },
    EventRule { id: "security.defender_detection", title: tr("Microsoft Defender detections","Détections de Microsoft Defender"), log: "Microsoft-Windows-Windows Defender/Operational",provider: "Microsoft-Windows-Windows Defender",event_id:1116,threshold:1,impact:tr("Defender recorded malware or potentially unwanted software. Its current disposition requires the protection history.","Defender a consigné un logiciel malveillant ou potentiellement indésirable. L’historique de protection précise son état actuel."),action:tr("Match the detection with its action and current status in Windows Security.","Retrouver l’action et l’état actuel de cette détection dans Sécurité Windows.") },
];
pub(super) const DEEP_EVENTS: &[EventRule] = &[
    EventRule { id: "storage.io_retry", title: tr("Retried disk I/O","Opérations disque réessayées"), log: "System",provider: "disk",event_id:153,threshold:2,impact:tr("Windows retried disk I/O. The affected operation may have taken longer.","Windows a réessayé des opérations disque, ce qui a pu les ralentir."),action:tr("Compare the recorded disk and time with storage load, controller logs and application symptoms.","Rapprocher le disque et l’heure de la charge de stockage, du journal du contrôleur et des symptômes.") },
    EventRule { id: "storage.surprise_removal", title: tr("Unexpected disk removal","Retrait de disque inattendu"), log: "System",provider: "disk",event_id:157,threshold:1,impact:tr("A device disappeared while Windows still expected the disk to be connected.","Un périphérique a disparu alors que Windows attendait encore la présence du disque."),action:tr("Identify the recorded disk and check whether its removal was intentional.","Identifier le disque de l’événement et vérifier si son retrait était volontaire.") },
    EventRule { id: "network.dns_timeout", title: tr("DNS resolution timeouts","Délais de résolution DNS dépassés"), log: "System",provider: "Microsoft-Windows-DNS-Client",event_id:1014,threshold:2,impact:tr("The client recorded multiple resolution timeouts. The entries may refer to different names.","Le client a enregistré plusieurs dépassements de délai de résolution, éventuellement pour des noms différents."),action:tr("Check the affected name, interface and configured resolvers before changing any settings.","Vérifier le nom concerné, l’interface et les résolveurs configurés avant toute modification.") },
    EventRule { id: "network.dhcp_failure", title: tr("DHCP address assignment failures","Échecs d’attribution d’adresse DHCP"), log: "Microsoft-Windows-Dhcp-Client/Admin",provider: "Microsoft-Windows-Dhcp-Client",event_id:1001,threshold:1,impact:tr("Windows recorded a failed DHCP address assignment. A later attempt may have succeeded.","Windows a consigné l’échec d’une attribution d’adresse DHCP. Une tentative ultérieure a pu réussir."),action:tr("Match the affected interface with its present address and expected assignment policy.","Comparer l’interface concernée à son adresse actuelle et au mode d’attribution attendu.") },
    EventRule { id: "memory.commit_exhaustion", title: tr("Low virtual memory events","Événements de mémoire virtuelle insuffisante"), log: "System",provider: "Microsoft-Windows-Resource-Exhaustion-Detector",event_id:2004,threshold:1,impact:tr("Windows diagnosed low virtual memory during the recorded session.","Windows a constaté un manque de mémoire virtuelle pendant la session enregistrée."),action:tr("Check committed memory against the commit limit under the same workload.","Comparer la mémoire engagée à sa limite pour la même charge de travail.") },
];

fn dirty_flags() -> Result<u32, u32> {
    let mut directory = vec![0u16; 32768];
    let mut mount = vec![0u16; 32768];
    let mut guid = [0u16; 64];
    // All three Win32 calls write into bounded UTF-16 buffers. Only Windows supplies the path.
    let length = unsafe { GetSystemWindowsDirectoryW(directory.as_mut_ptr(), directory.len() as u32) };
    if length == 0 { return Err(last_error()); }
    if length as usize >= directory.len() { return Err(ERROR_INSUFFICIENT_BUFFER); }
    if unsafe { GetVolumePathNameW(directory.as_ptr(), mount.as_mut_ptr(), mount.len() as u32) } == 0
        || unsafe { GetVolumeNameForVolumeMountPointW(mount.as_ptr(), guid.as_mut_ptr(), guid.len() as u32) } == 0 {
        return Err(last_error());
    }
    let end = guid.iter().position(|&ch| ch == 0).ok_or(ERROR_INVALID_DATA)?;
    let volume = guid[..end].strip_suffix(&[b'\\' as u16]).ok_or(ERROR_INVALID_DATA)?;
    let path = OsString::from_wide(volume);
    // Zero desired data access opens the volume for this FILE_ANY_ACCESS query only.
    let handle = OpenOptions::new().access_mode(0).share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .open(path).map_err(|e| e.raw_os_error().map_or(ERROR_INVALID_DATA, |c| c as u32))?;
    let mut flags = 0u32;
    let mut size = 0;
    // The synchronous control returns a single DWORD. There is no input buffer.
    let ok = unsafe { DeviceIoControl(handle.as_raw_handle(), FSCTL_IS_VOLUME_DIRTY, ptr::null(), 0,
        (&raw mut flags).cast(), size_of::<u32>() as u32, &mut size, ptr::null_mut()) };
    if ok == 0 { return Err(last_error()); }
    if size != size_of::<u32>() as u32 { return Err(ERROR_INVALID_DATA); }
    Ok(flags)
}

pub(super) fn filesystem(report: &mut Report) { report_dirty(report, dirty_flags()); }

fn report_dirty(report: &mut Report, result: Result<u32,u32>) {
    let id = "storage.system_volume_dirty";
    let title = tr("Windows volume dirty flag","Indicateur d’état du volume Windows");
    let flags = match result {Ok(value) => value, Err(code) => { report.unavailable(id,title,code); return; }};
    let dirty = flags & VOLUME_IS_DIRTY != 0;
    let evidence = if dirty {
        tr("FSCTL_IS_VOLUME_DIRTY returned VOLUME_IS_DIRTY for the volume hosting Windows.",
           "FSCTL_IS_VOLUME_DIRTY a renvoyé VOLUME_IS_DIRTY pour le volume qui héberge Windows.")
    } else {
        tr("The Windows volume dirty flag is clear. This query reads one status flag.",
           "Le marqueur de volume à vérifier est absent sur le volume Windows. Ce contrôle lit un indicateur d’état.")
    };
    report.check(id,title,if dirty {"review"} else {"ok"},evidence);
    if dirty {
        report.finding(id,title,evidence,tr("Windows has marked the volume for integrity checking.","Windows a signalé que l’intégrité du volume doit être vérifiée."),
            tr("Check the latest backup and review the volume's NTFS and disk events before planning maintenance.","Vérifier la sauvegarde la plus récente et les événements NTFS et disque du volume avant de planifier la maintenance."));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn dirty_marker_is_distinct_from_unavailable_or_reserved_bits() {
        for (sample, status, findings) in [(Ok(0),"ok",0),(Ok(2),"ok",0),(Ok(3),"review",1),(Err(5),"unavailable",0)] {
            let mut report=Report::default(); report_dirty(&mut report,sample);
            assert_eq!(report.checks[0]["status"],status); assert_eq!(report.findings.len(),findings);
        }
    }
}
