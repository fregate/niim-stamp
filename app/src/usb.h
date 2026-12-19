#import <IOKit/IOKitLib.h>
#import <IOKit/serial/IOSerialKeys.h>
#include <sys/ioctl.h>
#include <termios.h>

// Never open a serial device during discovery. Associate each callout with
// its USB ancestor, excluding Bluetooth, system consoles and virtual ports.
typedef void (*PortVisitor)(void *, const char *, const char *);
static NSString * usbText(io_registry_entry_t entry, CFStringRef key)
{
	id value = CFBridgingRelease(IORegistryEntryCreateCFProperty(entry, key, NULL, 0));
	return [value isKindOfClass:NSString.class] ? value : @"";
}
int usb_ports(void * ctx, PortVisitor visit)
{
	@autoreleasepool
	{
		io_iterator_t iter = 0;
		if (IOServiceGetMatchingServices(kIOMainPortDefault, IOServiceMatching(kIOSerialBSDServiceValue), &iter)
			!= KERN_SUCCESS)
			return -1;
		io_service_t entry;
		while ((entry = IOIteratorNext(iter)))
		{
			NSString * path = usbText(entry, CFSTR(kIOCalloutDeviceKey));
			if ([path hasPrefix:@"/dev/cu."])
			{
				io_registry_entry_t parent;
				while (IORegistryEntryGetParentEntry(entry, kIOServicePlane, &parent) == KERN_SUCCESS)
				{
					IOObjectRelease(entry);
					entry = parent;
					if (IOObjectConformsTo(entry, "IOUSBHostDevice") || IOObjectConformsTo(entry, "IOUSBDevice"))
					{
						NSString * name = usbText(entry, CFSTR("USB Product Name"));
						visit(ctx, path.UTF8String, name.UTF8String);
						break;
					}
				}
			}
			IOObjectRelease(entry);
		}
		IOObjectRelease(iter);
		// A USB device may enumerate even when no serial driver attaches.
		if (IOServiceGetMatchingServices(kIOMainPortDefault, IOServiceMatching("IOUSBHostDevice"), &iter)
			== KERN_SUCCESS)
		{
			while ((entry = IOIteratorNext(iter)))
			{
				NSString * name = usbText(entry, CFSTR("USB Product Name"));
				NSString * vendor = usbText(entry, CFSTR("USB Vendor Name"));
				if ([vendor localizedCaseInsensitiveContainsString:@"NIIMBOT"] ||
					[vendor localizedCaseInsensitiveContainsString:@"Jingchen"] ||
					[name localizedCaseInsensitiveContainsString:@"NIIMBOT"] ||
					[name localizedCaseInsensitiveContainsString:@"Label Printer"])
					visit(ctx, "", name.UTF8String);
				IOObjectRelease(entry);
			}
			IOObjectRelease(iter);
		}
		return 0;
	}
}

int usb_configure(int fd)
{
	struct termios t;
	if (tcgetattr(fd, &t) < 0 || ioctl(fd, TIOCEXCL) < 0)
		return -1;
	cfmakeraw(&t);
	t.c_cflag &= ~(CSIZE | PARENB | CSTOPB | CRTSCTS | CDTR_IFLOW | CDSR_OFLOW | CCAR_OFLOW);
	t.c_cflag |= CS8 | CLOCAL | CREAD;
	t.c_cc[VMIN] = 1;
	t.c_cc[VTIME] = 0;
	if (cfsetspeed(&t, B230400) < 0 || tcsetattr(fd, TCSANOW, &t) < 0)
		return -1;
	return tcflush(fd, TCIFLUSH);
}
