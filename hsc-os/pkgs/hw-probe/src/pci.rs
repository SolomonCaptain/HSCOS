use polished_pci::{PciAccess, PciDevice, pci_enumeration_demo};

#[derive(Serialize, Deserialize, Debug)]
struct PciDeviceInfo {
    bus: u8,
    device: u8,
    function: u8,
    vendor_id: u16,
    device_id: u16,
    class_code: u8,
    subclass: u8,
    vendor_name: String,
    device_type: String,
}

pub fn enumerate_pci_devices() -> Vec<PciDeviceInfo> {
    let mut devices = Vec::new();

    // 手动扫描 PCIe 设备
    for bus in 0..=0 {  // 通常先扫描总线 0，实际应扫描所有总线
        for device in 0..32 {
            for function in 0..8 {
                // 读取 PCI 配置空间获取信息
                // 需要直接端口 I/O 操作，unsafe 代码块
                let vendor_id = unsafe { read_pci_config(bus, device, function, 0) as u16 };
                if vendor_id != 0xFFFF {    // 有效设备
                    let device_id = (unsafe { read_pci_config(bus, device, function, 2) } >> 16) as u16;
                    let class = unsafe { read_pci_config(bus, device, function, 8) };
                    let class_code = (class >> 24) as u8;
                    let subclass = (class >> 16) as u8;

                    devices.push(PciDeviceInfo {
                        bus,
                        device,
                        function,
                        vendor_id,
                        device_id,
                        class_code,
                        subclass,
                        vendor_name: lookup_vendor(vendor_id),
                        device_type: get_device_type(class_code, subclass),
                    });
                }
            }
        }
    }

    devices
}