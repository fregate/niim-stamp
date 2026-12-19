#import <AppKit/AppKit.h>
#import <CoreBluetooth/CoreBluetooth.h>
#import "usb.h"
extern void notice(int kind, const char * s, const unsigned char * data, size_t len);
static void errorText(NSString * s)
{
	notice(4, s.UTF8String, NULL, 0);
}
// NotDetermined is the first-use path. Let CoreBluetooth ask for consent
// only after the user starts a search.
static BOOL permissionBlocked(CBManagerState state)
{
	CBManagerAuthorization permission = CBManager.authorization;
	if (permission == CBManagerAuthorizationRestricted)
	{
		notice(11, "", NULL, 0);
		return YES;
	}
	if (permission == CBManagerAuthorizationDenied || state == CBManagerStateUnauthorized)
	{
		notice(10, "", NULL, 0);
		return YES;
	}
	return NO;
}
@interface LabelRadio : NSObject <CBCentralManagerDelegate, CBPeripheralDelegate>
@property CBCentralManager * central;
@property NSMutableDictionary * seen;
@property CBPeripheral * unit;
@property CBCharacteristic * writeChar;
@property CBCharacteristic * notifyChar;
@property NSData * pending;
@property NSUInteger offset;
@property BOOL scanning;
@property int version;
@property NSUInteger unresolved;
@property BOOL writing;
@property CBCharacteristicWriteType mode;
@property BOOL printerName;
@end
static LabelRadio * radio;
@implementation LabelRadio
- (void)scan
{
	if (!_scanning || _central.state == CBManagerStateUnknown || _central.state == CBManagerStateResetting)
		return;
	if (_central.state != CBManagerStatePoweredOn)
	{
		_scanning = NO;
		errorText(_central.state == CBManagerStatePoweredOff ? @"Включите Bluetooth на Mac."
															 : @"Bluetooth недоступен.");
		return;
	}
	[_central scanForPeripheralsWithServices:nil options:nil];
	int v = ++_version;
	dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 9 * NSEC_PER_SEC), dispatch_get_main_queue(), ^{
		if (v == self.version && self.scanning)
		{
			[self.central stopScan];
			self.scanning = NO;
			notice(5, "", NULL, 0);
		}
	});
}
- (void)centralManagerDidUpdateState:(CBCentralManager *)central
{
	if (central != self.central || (!_scanning && !_unit))
		return;
	if (permissionBlocked(central.state))
	{
		_scanning = NO;
		return;
	}
	if (central.state != CBManagerStatePoweredOn && _unit)
		errorText(@"Bluetooth недоступен.");
	[self scan];
}
- (void)centralManager:(CBCentralManager *)central
	didDiscoverPeripheral:(CBPeripheral *)p
		advertisementData:(NSDictionary *)adv
					 RSSI:(NSNumber *)rssi
{
	NSString * name = adv[CBAdvertisementDataLocalNameKey] ?: p.name;
	if (!name.length || !_scanning)
		return;
	NSString * key = p.identifier.UUIDString;
	if (_seen[key])
		return;
	_seen[key] = p;
	notice(1, [NSString stringWithFormat:@"%@\t%@", key, name].UTF8String, NULL, 0);
}
- (void)centralManager:(CBCentralManager *)c didConnectPeripheral:(CBPeripheral *)p
{
	if (p == _unit)
	{
		notice(12, "BLE: связь установлена, ищем сервисы", NULL, 0);
		p.delegate = self;
		[p discoverServices:nil];
	}
}
- (void)centralManager:(CBCentralManager *)c didDisconnectPeripheral:(CBPeripheral *)p error:(NSError *)e
{
	if (p == _unit)
	{
		_unit = nil;
		errorText(@"Связь с принтером прервана.");
	}
}
- (void)centralManager:(CBCentralManager *)c didFailToConnectPeripheral:(CBPeripheral *)p error:(NSError *)e
{
	if (p == _unit)
		errorText(@"Не удалось подключиться к принтеру.");
}
- (void)peripheral:(CBPeripheral *)p didDiscoverServices:(NSError *)err
{
	if (p != _unit)
		return;
	if (err)
	{
		errorText(err.localizedDescription);
		return;
	}
	_unresolved = p.services.count;
	if (!_unresolved)
	{
		errorText(@"Bluetooth подключён, но устройство не сообщило о доступных сервисах.");
		return;
	}
	for (CBService * s in p.services)
		[p discoverCharacteristics:nil forService:s];
}
- (void)peripheral:(CBPeripheral *)p didDiscoverCharacteristicsForService:(CBService *)s error:(NSError *)err
{
	if (p != _unit || !_unresolved)
		return;
	if (err)
		notice(12, err.localizedDescription.UTF8String, NULL, 0);
	if (--_unresolved)
		return;
	// Prefer a known duplex endpoint. Some models use separate TX/RX UUIDs.
	NSArray * services = @[
		@"E7810A71-73AE-499D-8C15-FAA9AEF0C3F2",
		@"0000E0FF-3C17-D293-8E48-14FE2E4DA212",
		@"49535343-FE7D-4AE5-8FA9-9FAFD205E455",
		@"FFE0"
	];
	NSArray * keys = @[ @"BEF8D6C9-9C21-4C9E-B632-BD58C1009F9F", @"FFE1", @"49535343-8841-43F4-A8D4-ECBE34729BB3" ];
	int best = 0;
	for (CBService * service in p.services)
	{
		BOOL known = [services containsObject:service.UUID.UUIDString];
		for (CBCharacteristic * tx in service.characteristics)
		{
			notice(12,
				   [NSString stringWithFormat:@"GATT %@ / %@ 0x%lX",
											  service.UUID.UUIDString,
											  tx.UUID.UUIDString,
											  (unsigned long)tx.properties]
					   .UTF8String,
				   NULL,
				   0);
			if (!(tx.properties & (CBCharacteristicPropertyWriteWithoutResponse | CBCharacteristicPropertyWrite)))
				continue;
			BOOL match = [keys containsObject:tx.UUID.UUIDString];
			// A recognised label printer can advertise a vendor-specific
			// duplex service without one of the SDK's hard-coded UUIDs.
			BOOL candidate = _printerName && service.UUID.UUIDString.length > 4
				&& (tx.properties & CBCharacteristicPropertyWriteWithoutResponse)
				&& (tx.properties & CBCharacteristicPropertyNotify);
			if (!known && !match && !candidate)
				continue;
			for (CBCharacteristic * rx in service.characteristics)
			{
				if (!(rx.properties & (CBCharacteristicPropertyNotify | CBCharacteristicPropertyIndicate)))
					continue;
				int score = 1 + known * 10 + match * 20 + (tx == rx) * 4
					+ ((tx.properties & CBCharacteristicPropertyWriteWithoutResponse) ? 2 : 0)
					+ ((rx.properties & CBCharacteristicPropertyNotify) ? 1 : 0);
				if (score > best)
				{
					best = score;
					_writeChar = tx;
					_notifyChar = rx;
				}
			}
		}
	}
	if (!best)
	{
		errorText(@"Bluetooth подключён, но канал обмена с принтером не найден.");
		return;
	}
	_mode = (_writeChar.properties & CBCharacteristicPropertyWriteWithoutResponse)
		? CBCharacteristicWriteWithoutResponse
		: CBCharacteristicWriteWithResponse;
	notice(12,
		   [NSString stringWithFormat:@"TX %@ (%ld), RX %@",
									  _writeChar.UUID.UUIDString,
									  (long)_mode,
									  _notifyChar.UUID.UUIDString]
			   .UTF8String,
		   NULL,
		   0);
	if (_notifyChar.properties & CBCharacteristicPropertyRead)
		[p readValueForCharacteristic:_notifyChar];
	[p setNotifyValue:YES forCharacteristic:_notifyChar];
}
- (void)peripheral:(CBPeripheral *)p
	didUpdateNotificationStateForCharacteristic:(CBCharacteristic *)ch
										  error:(NSError *)err
{
	if (p != _unit || ch != _notifyChar)
		return;
	if (err || !ch.isNotifying)
		errorText(@"Уведомления принтера недоступны.");
	else
		notice(2, "", NULL, 0);
}
- (void)peripheral:(CBPeripheral *)p didUpdateValueForCharacteristic:(CBCharacteristic *)ch error:(NSError *)err
{
	if (p == _unit && ch == _notifyChar && err)
		notice(12, err.localizedDescription.UTF8String, NULL, 0);
	if (p == _unit && ch == _notifyChar && !err && ch.value.length)
		notice(3, "", ch.value.bytes, ch.value.length);
}
- (void)flush
{
	NSUInteger max = [_unit maximumWriteValueLengthForType:_mode];
	while (max && _pending && !_writing
		   && (_mode == CBCharacteristicWriteWithResponse || _unit.canSendWriteWithoutResponse))
	{
		NSUInteger n = MIN(max, _pending.length - _offset);
		_writing = (_mode == CBCharacteristicWriteWithResponse);
		[_unit writeValue:[_pending subdataWithRange:NSMakeRange(_offset, n)] forCharacteristic:_writeChar type:_mode];
		_offset += n;
		if (_offset == _pending.length)
			_pending = nil;
	}
}
- (void)peripheral:(CBPeripheral *)p didWriteValueForCharacteristic:(CBCharacteristic *)ch error:(NSError *)error
{
	if (p != _unit || ch != _writeChar)
		return;
	_writing = NO;
	if (error)
	{
		errorText(error.localizedDescription);
		return;
	}
	[self flush];
}
- (void)peripheralIsReadyToSendWriteWithoutResponse:(CBPeripheral *)p
{
	if (p == _unit)
		[self flush];
}
@end
void stop_radio(void)
{
	radio.scanning = NO;
	if (radio.central.isScanning)
		[radio.central stopScan];
	CBPeripheral * old = radio.unit;
	radio.unit = nil;
	old.delegate = nil;
	if (old && radio.central.state == CBManagerStatePoweredOn)
		[radio.central cancelPeripheralConnection:old];
	radio.pending = nil;
	radio.writing = NO;
	radio.unresolved = 0;
	radio.writeChar = nil;
	radio.notifyChar = nil;
}
void release_radio(void)
{
	// A later retry should obtain a new manager after a permission change.
	radio.central.delegate = nil;
	stop_radio();
	radio = nil;
}
// A standalone Cargo executable can have an embedded plist but still
// inherit the host's privacy identity. Never start CoreBluetooth there.
int bluetooth_bundle_ready(void)
{
	@autoreleasepool
	{
		NSBundle * bundle = NSBundle.mainBundle;
		id usage = [bundle objectForInfoDictionaryKey:@"NSBluetoothAlwaysUsageDescription"];
		return [bundle.bundleURL.pathExtension isEqualToString:@"app"] &&
			[bundle.bundleIdentifier isEqualToString:@"local.labeldesk.studio"] && [usage isKindOfClass:NSString.class]
			&& [usage stringByTrimmingCharactersInSet:NSCharacterSet.whitespaceAndNewlineCharacterSet].length > 0;
	}
}
void scan_radio(void)
{
	if (!bluetooth_bundle_ready())
	{
		errorText(@"Для поиска принтера откройте «Оттиск» как приложение macOS. В этом окне Bluetooth недоступен.");
		return;
	}
	if (permissionBlocked(CBManagerStateUnknown))
		return;
	if (!radio)
	{
		radio = [LabelRadio new];
		radio.central = [[CBCentralManager alloc] initWithDelegate:radio queue:nil options:nil];
	}
	stop_radio();
	radio.seen = [NSMutableDictionary new];
	radio.scanning = YES;
	[radio scan];
}
void connect_radio(const char * idstr, int printerName)
{
	if (!radio)
	{
		errorText(@"Повторите поиск.");
		return;
	}
	if (permissionBlocked(radio.central.state))
		return;
	stop_radio();
	radio.printerName = printerName != 0;
	radio.unit = radio.seen[@(idstr)];
	if (radio.unit)
		[radio.central connectPeripheral:radio.unit options:nil];
	else
		errorText(@"Повторите поиск.");
}
int send_radio(const unsigned char * p, size_t n)
{
	if (!radio.writeChar || radio.unit.state != CBPeripheralStateConnected || radio.pending || radio.writing)
		return 0;
	radio.pending = [NSData dataWithBytes:p length:n];
	radio.offset = 0;
	[radio flush];
	return 1;
}
void pick(int kind)
{
	if (kind == 2)
	{
		NSSavePanel * s = [NSSavePanel savePanel];
		s.nameFieldStringValue = @"Этикетка.png";
		if ([s runModal] == NSModalResponseOK)
			notice(8, s.URL.path.UTF8String, NULL, 0);
		return;
	}
	NSOpenPanel * p = [NSOpenPanel openPanel];
	p.canChooseDirectories = kind == 1 || kind == 3;
	if (kind == 3)
	{
		p.directoryURL =
			[NSURL fileURLWithPath:[NSHomeDirectory()
									   stringByAppendingPathComponent:@"Library/Containers/com.niimbot.print/Data"]];
		p.message = @"Выберите только папку с рисунками, которые можно перенести.";
		p.showsHiddenFiles = YES;
	}
	p.canChooseFiles = kind == 0;
	p.allowsMultipleSelection = YES;
	if ([p runModal] == NSModalResponseOK)
		for (NSURL * u in p.URLs)
			notice(6, u.path.UTF8String, NULL, 0);
}
void paste_art(void)
{
	NSPasteboard * b = NSPasteboard.generalPasteboard;
	NSURL * u = [[b readObjectsForClasses:@[ NSURL.class ] options:@{
		NSPasteboardURLReadingFileURLsOnlyKey : @YES
	}] firstObject];
	if (u)
	{
		notice(6, u.path.UTF8String, NULL, 0);
		return;
	}
	NSData * d = [b dataForType:NSPasteboardTypePNG];
	if (!d)
		d = [b dataForType:@"public.svg-image"];
	if (!d)
		d = [b dataForType:NSPasteboardTypePDF];
	if (!d)
		d = [b dataForType:NSPasteboardTypeTIFF];
	if (!d)
	{
		NSString * v = [b stringForType:NSPasteboardTypeString];
		if ([v containsString:@"<svg"])
			d = [v dataUsingEncoding:NSUTF8StringEncoding];
	}
	notice(7, "", d.bytes, d.length);
}
void decode_pdf(const unsigned char * bytes, size_t n)
{
	NSPDFImageRep * doc = [NSPDFImageRep imageRepWithData:[NSData dataWithBytes:bytes length:n]];
	NSSize size = doc.size;
	if (size.width <= 0 || size.height <= 0)
		return;
	CGFloat k = 2048 / MAX(size.width, size.height);
	NSInteger w = MAX(1, round(size.width * k)), h = MAX(1, round(size.height * k));
	NSBitmapImageRep * out = [[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL
																	 pixelsWide:w
																	 pixelsHigh:h
																  bitsPerSample:8
																samplesPerPixel:4
																	   hasAlpha:YES
																	   isPlanar:NO
																 colorSpaceName:NSDeviceRGBColorSpace
																	bytesPerRow:0
																   bitsPerPixel:0];
	[NSGraphicsContext saveGraphicsState];
	NSGraphicsContext.currentContext = [NSGraphicsContext graphicsContextWithBitmapImageRep:out];
	[NSColor.whiteColor setFill];
	NSRectFill(NSMakeRect(0, 0, w, h));
	[doc drawInRect:NSMakeRect(0, 0, w, h)];
	[NSGraphicsContext restoreGraphicsState];
	NSData * d = [out representationUsingType:NSBitmapImageFileTypePNG properties:@{}];
	if (d.length)
		notice(9, "", d.bytes, d.length);
}

// Called exclusively by the Install button. Never merge with another copy.
int install_application(void)
{
    @autoreleasepool {
        NSBundle *bundle = NSBundle.mainBundle;
        if (![bundle.bundleIdentifier isEqualToString:@"local.labeldesk.studio"] ||
            ![bundle.bundleURL.pathExtension isEqualToString:@"app"]) return -1;
        NSURL *destination = [NSURL fileURLWithPath:@"/Applications/Оттиск.app"];
        NSFileManager *files = NSFileManager.defaultManager;
        if ([files fileExistsAtPath:destination.path]) return 0;
        NSError *error = nil;
        if ([files copyItemAtURL:bundle.bundleURL toURL:destination error:&error]) {
            [NSWorkspace.sharedWorkspace activateFileViewerSelectingURLs:@[ destination ]];
            return 1;
        }
        [NSWorkspace.sharedWorkspace activateFileViewerSelectingURLs:@[ bundle.bundleURL ]];
        return -1;
    }
}
