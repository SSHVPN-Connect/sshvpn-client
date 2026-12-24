#import <Cocoa/Cocoa.h>

extern void ssh_menu_wake(void);

@interface SSHList : NSView
@end
@implementation SSHList
- (BOOL)isFlipped { return YES; }
@end

// A template image follows the menu bar tint, including on a second display.
static NSImage *mark(BOOL connected) {
    NSImage *image = [NSImage imageWithSize:NSMakeSize(20,20) flipped:YES drawingHandler:^BOOL(NSRect rect) {
        NSAffineTransform *scale = [NSAffineTransform transform];
        [scale scaleBy:20.0/24];
        [scale concat];
        [NSColor.blackColor set];
        if (connected) {
            [[NSBezierPath bezierPathWithRoundedRect:NSMakeRect(1,1,22,22) xRadius:5.6 yRadius:5.6] fill];
            NSGraphicsContext.currentContext.compositingOperation = NSCompositingOperationClear;
        }
        for (int i=0; i<2; ++i) {
            CGFloat x=9.5*i, y=1.7*i;
            NSBezierPath *path=[NSBezierPath bezierPath];
            path.lineWidth=2.15;
            path.lineCapStyle=NSLineCapStyleRound;
            path.lineJoinStyle=NSLineJoinStyleRound;
            [path moveToPoint:NSMakePoint(x+4.1,y+8.3)];
            [path curveToPoint:NSMakePoint(x+10,y+9.2) controlPoint1:NSMakePoint(x+5.4,y+5.3) controlPoint2:NSMakePoint(x+11,y+5.5)];
            [path curveToPoint:NSMakePoint(x+8.1,y+11.9) controlPoint1:NSMakePoint(x+9.9,y+10) controlPoint2:NSMakePoint(x+9,y+11)];
            [path lineToPoint:NSMakePoint(x+4,y+16.3)];
            [path lineToPoint:NSMakePoint(x+10,y+16.3)];
            [path stroke];
        }
        return YES;
    }];
    image.template=YES;
    return image;
}

// Do not activate SSH Tunnel or bring its main window into a browser's Space.
@interface SSHMenuPanel : NSPanel
@end
@implementation SSHMenuPanel
- (BOOL)canBecomeKeyWindow { return YES; }
- (BOOL)canBecomeMainWindow { return NO; }
@end

static NSColor *rgb(unsigned color) {
    return [NSColor colorWithSRGBRed:(color>>16)/255.0 green:((color>>8)&255)/255.0 blue:(color&255)/255.0 alpha:1];
}
static NSTextField *caption(NSView *parent, NSString *text, NSRect frame, CGFloat size, NSFontWeight weight, NSColor *color) {
    NSTextField *label=[NSTextField labelWithString:text];
    label.frame=frame;
    label.font=[NSFont systemFontOfSize:size weight:weight];
    label.textColor=color;
    label.lineBreakMode=NSLineBreakByTruncatingTail;
    [parent addSubview:label];
    return label;
}

static void symbol(NSView *parent, NSString *name, NSRect frame, NSColor *color) {
    NSImageView *icon=[NSImageView imageViewWithImage:[NSImage imageWithSystemSymbolName:name accessibilityDescription:nil]];
    icon.frame=frame;
    icon.contentTintColor=color;
    [parent addSubview:icon];
}

static void panelFill(NSView *view, NSColor *color, CGFloat radius) {
    view.wantsLayer=YES;
    view.layer.cornerRadius=radius;
    view.layer.backgroundColor=color.CGColor;
}

@interface SSHMenuButton : NSButton
@property(strong) NSTrackingArea *tracking;
@property(strong) NSColor *rest, *hover;
@end
@implementation SSHMenuButton
- (BOOL)acceptsFirstMouse:(NSEvent *)event { return YES; }
- (NSView *)hitTest:(NSPoint)point {return [super hitTest:point] ? self : nil;}
- (void)updateTrackingAreas {
    [super updateTrackingAreas];
    if (_tracking) [self removeTrackingArea:_tracking];
    if (!_hover) return;
    _tracking=[[NSTrackingArea alloc] initWithRect:NSZeroRect options:NSTrackingMouseEnteredAndExited|NSTrackingActiveAlways|NSTrackingInVisibleRect owner:self userInfo:nil];
    [self addTrackingArea:_tracking];
}
- (void)mouseEntered:(NSEvent *)event { if(self.enabled) self.layer.backgroundColor=_hover.CGColor; }
- (void)mouseExited:(NSEvent *)event { self.layer.backgroundColor=_rest.CGColor; }
- (void)style:(NSColor *)rest hover:(NSColor *)hover {
    _rest=rest; _hover=hover;
    self.title=@""; self.bordered=NO;
    panelFill(self,rest,9);
    [self updateTrackingAreas];
}
@end

@interface SSHPower : SSHMenuButton
@end
@implementation SSHPower
- (void)drawRect:(NSRect)dirty {
    [(self.state==NSControlStateValueOn ? rgb(0x32b962) : rgb(0x686a72)) setFill];
    [[NSBezierPath bezierPathWithRoundedRect:self.bounds xRadius:12.5 yRadius:12.5] fill];
    [(self.enabled ? NSColor.whiteColor : rgb(0xc8cdd3)) setFill];
    [[NSBezierPath bezierPathWithOvalInRect:NSMakeRect(self.state?22:2,2,21,21)] fill];
}
@end

@interface SSHNodeButton : SSHMenuButton
@property NSInteger node;
@end
@implementation SSHNodeButton
@end

@interface SSHQuickMenu : NSObject <NSSearchFieldDelegate>
@property(strong) id localMonitor, globalMonitor;
@property(strong) NSNumber *expanded;
@property NSInteger pendingNode;
@property(weak) NSSearchField *search;
@property(weak) NSScrollView *scroll;
@property(weak) NSTextField *noResults;
@property CGFloat fullHeight;
@property(weak) NSTextField *download, *upload, *duration;
@property uint64_t statsSecond;
@property BOOL choseExpansion;
@property(strong) NSStatusItem *item;
@property(strong) SSHMenuPanel *popup;
@property(strong) NSScreen *anchorScreen;
@property NSPoint anchor;
@property(strong) NSImage *onIcon, *offIcon;
@property(copy) NSDictionary *model;
@property(copy) NSString *filter;
@property NSInteger pending;
@property(weak) NSWindow *main;
@property BOOL trayOnly;
@end

@implementation SSHQuickMenu
- (instancetype)init {
    if ((self=[super init])) {
        _main=NSApp.mainWindow ?: NSApp.keyWindow;
        _item=[NSStatusBar.systemStatusBar statusItemWithLength:NSVariableStatusItemLength];
        _item.button.target=self;
        _item.button.action=@selector(toggle:);
        [_item.button sendActionOn:NSEventMaskLeftMouseDown];
        [_item.button setAccessibilityLabel:@"SSH Tunnel"];
        _popup=[[SSHMenuPanel alloc] initWithContentRect:NSMakeRect(0,0,354,200)
            styleMask:NSWindowStyleMaskBorderless|NSWindowStyleMaskNonactivatingPanel
            backing:NSBackingStoreBuffered defer:NO];
        _popup.releasedWhenClosed=NO;
        _popup.hidesOnDeactivate=NO;
        _popup.becomesKeyOnlyIfNeeded=YES;
        _popup.opaque=NO;
        _popup.hasShadow=YES;
        _popup.backgroundColor=NSColor.clearColor;

        _popup.level=NSStatusWindowLevel;
        _popup.collectionBehavior=NSWindowCollectionBehaviorTransient |
            NSWindowCollectionBehaviorIgnoresCycle | NSWindowCollectionBehaviorCanJoinAllSpaces |
            NSWindowCollectionBehaviorFullScreenAuxiliary | NSWindowCollectionBehaviorCanJoinAllApplications;
        _onIcon=mark(YES);
        _offIcon=mark(NO);
    }
    return self;
}
- (void)toggle:(id)sender {
    if (_popup.visible) { [self dismiss]; return; }
    // Snapshot the anchor while the menu bar is visible. The button window
    // can move offscreen as soon as the pointer returns to the video.
    NSStatusBarButton *button=_item.button;
    NSRect rect=[button.window convertRectToScreen:[button convertRect:button.bounds toView:nil]];
    NSPoint mouse=NSEvent.mouseLocation;
    _anchorScreen=button.window.screen ?: NSScreen.mainScreen;
    if(NSApp.currentEvent.window==button.window){
        for(NSScreen *screen in NSScreen.screens) if(NSPointInRect(mouse,screen.frame)){_anchorScreen=screen;break;}
    }
    NSRect screen=_anchorScreen.frame;
    CGFloat bar=MAX(_anchorScreen.safeAreaInsets.top,NSStatusBar.systemStatusBar.thickness);
    CGFloat top=NSMaxY(screen)-bar;
    CGFloat x=NSMidX(rect);
    if(!NSIntersectsRect(rect,screen)) x=mouse.x;
    else if(fabs(NSMinY(rect)-top)<12) top=MIN(top,NSMinY(rect));
    _anchor=NSMakePoint(round(x),round(top)-5);
    _choseExpansion=NO; _expanded=nil;
    [self rebuild];
    [_popup orderFrontRegardless];
    ssh_menu_wake();
    [self startMonitoring];
}
- (void)lostFocus:(NSNotification *)note { [self dismiss]; }
- (void)startMonitoring {
    if(_localMonitor)return;
    [NSNotificationCenter.defaultCenter addObserver:self selector:@selector(lostFocus:) name:NSApplicationDidResignActiveNotification object:NSApp];
    __weak SSHQuickMenu *weakSelf=self;
    NSEventMask clicks=NSEventMaskLeftMouseDown|NSEventMaskRightMouseDown|NSEventMaskOtherMouseDown;
    _globalMonitor=[NSEvent addGlobalMonitorForEventsMatchingMask:clicks handler:^(NSEvent *event){
        [weakSelf dismiss];
    }];
    _localMonitor=[NSEvent addLocalMonitorForEventsMatchingMask:clicks|NSEventMaskKeyDown handler:^NSEvent *(NSEvent *event){
        SSHQuickMenu *m=weakSelf;
        if(event.type==NSEventTypeKeyDown){
            if(event.keyCode==53){ [m dismiss]; return nil; }
        } else if(event.window!=m.popup && event.window!=m.item.button.window){
            [m dismiss];
        }
        return event;
    }];
    // Let AppKit manage key status. Never activate the main window over a full-screen Space.
    [NSWorkspace.sharedWorkspace.notificationCenter addObserver:self selector:@selector(lostFocus:) name:NSWorkspaceActiveSpaceDidChangeNotification object:nil];
    for (NSNotificationName name in @[NSWindowWillEnterFullScreenNotification,NSWindowWillExitFullScreenNotification,NSApplicationDidChangeScreenParametersNotification,NSApplicationDidHideNotification]) {
        [NSNotificationCenter.defaultCenter addObserver:self selector:@selector(lostFocus:) name:name object:nil];
    }
}
- (void)dismiss {
    [_popup orderOut:nil];
    _anchorScreen=nil;
    _expanded=nil;
    [NSWorkspace.sharedWorkspace.notificationCenter removeObserver:self name:NSWorkspaceActiveSpaceDidChangeNotification object:nil];
    for (NSNotificationName name in @[NSWindowWillEnterFullScreenNotification,NSWindowWillExitFullScreenNotification,NSApplicationDidChangeScreenParametersNotification,NSApplicationDidHideNotification,NSApplicationDidResignActiveNotification]) [NSNotificationCenter.defaultCenter removeObserver:self name:name object:nil];
    if(_localMonitor) [NSEvent removeMonitor:_localMonitor];
    if(_globalMonitor) [NSEvent removeMonitor:_globalMonitor];
    _localMonitor=nil; _globalMonitor=nil;
    _search=nil; _scroll=nil; _filter=nil;
}
- (void)expand:(NSButton *)sender {
    NSNumber *key=@(sender.tag-1);
    _expanded=[key isEqual:_expanded]?nil:key;
    _choseExpansion=YES; _search=nil;
    [self rebuild];
    ssh_menu_wake();
}
- (void)controlTextDidChange:(NSNotification *)note {
    if(note.object!=_search) return;
    NSView *doc=_scroll.documentView;
    CGFloat y=NSMaxY(_search.frame)+4;
    NSString *q=[_search.stringValue stringByTrimmingCharactersInSet:NSCharacterSet.whitespaceAndNewlineCharacterSet];
    NSInteger matches=0, total=0;
    for(NSView *view in doc.subviews) {
        if(![view isKindOfClass:SSHNodeButton.class]) continue;
        ++total;
        view.hidden=q.length && ![view.toolTip localizedCaseInsensitiveContainsString:q];
        if(!view.hidden) {
            [view setFrameOrigin:NSMakePoint(view.frame.origin.x,y)];
            y+=34; ++matches;
        }
    }
    _noResults.hidden=matches>0;
    if(!matches)y+=34;
    CGFloat delta=34*(total-MAX(1,matches));
    for(NSButton *b in doc.subviews) {
        if([b isKindOfClass:NSButton.class] && ![b isKindOfClass:SSHNodeButton.class] && b.tag>_expanded.integerValue+1){
            [b setFrameOrigin:NSMakePoint(0,y)];
            y+=46;
        }
    }
    [doc setFrameSize:NSMakeSize(doc.frame.size.width,_fullHeight-delta)];
    [_search scrollRectToVisible:_search.bounds];
}
- (void)hideToTray {
    [self dismiss];
    if (!_main) {
        for (NSWindow *window in NSApp.windows) {
            if (![window isKindOfClass:NSPanel.class] && (window.styleMask & NSWindowStyleMaskTitled)) {
                _main=window;
                break;
            }
        }
    }
    if (!_main) return;
    // Hiding NSApp would restore all its windows when the panel is shown.
    _trayOnly=YES;
    [_main orderOut:nil];
    [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
}
- (void)open:(id)sender {
    [self dismiss];
    if (_trayOnly) {
        _trayOnly=NO;
        [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
    }
    [NSApp unhide:nil];
    [NSApp activateIgnoringOtherApps:YES];
    if (_main.miniaturized) [_main deminiaturize:nil];
    [_main makeKeyAndOrderFront:nil];
}
- (void)send:(NSControl *)sender {
    if (_pending) return;
    _pending=sender.tag;
    _pendingNode=[sender isKindOfClass:SSHNodeButton.class]?((SSHNodeButton *)sender).node:-1;
    // Keep connection progress visible for the switch, profiles and subscription nodes.
    if (_pending == -2) [self dismiss]; // Quit
    ssh_menu_wake();
}
- (void)selectFilter:(NSSegmentedControl *)sender {
    _filter=sender.selectedSegment ? [sender labelForSegment:sender.selectedSegment] : nil;
    [self rebuild];
    ssh_menu_wake();
}
- (void)rebuild {
    BOOL en=[_model[@"en"] boolValue], ready=[_model[@"ready"] boolValue], busy=[_model[@"busy"] boolValue];
    NSArray *rows=_model[@"rows"];
    NSMutableArray *tabs=[NSMutableArray arrayWithObject:en?@"All":@"Все"];
    for (NSString *mode in @[@"AWG",@"VLESS",@"SSH VPN",@"SOCKS5"]) {
        for (NSDictionary *row in rows) if ([mode isEqual:row[@"mode"]]) { [tabs addObject:mode]; break; }
    }
    if (!_filter || ![tabs containsObject:_filter]) _filter=nil;
    NSUInteger count=0;
    for (NSDictionary *row in rows) if (!_filter || [_filter isEqual:row[@"mode"]]) ++count;
    if(!_choseExpansion) {
        _expanded=nil;
        for(NSDictionary *row in rows) if([row[@"nodes"] count] && [row[@"active"] boolValue]) _expanded=row[@"index"];
    }
    NSArray *nodes=nil;
    for(NSDictionary *row in rows) if([row[@"index"] isEqual:_expanded] && (!_filter || [_filter isEqual:row[@"mode"]])) nodes=row[@"nodes"];
    NSString *query=_search.stringValue;
    BOOL editing=_search.currentEditor!=nil;
    CGFloat offset=_scroll.contentView.bounds.origin.y;
    BOOL light=[_model[@"light"] boolValue], running=[_model[@"running"] boolValue];
    BOOL stopping=[_model[@"disconnecting"] boolValue];
    BOOL showList=rows.count>1 || [rows.firstObject[@"nodes"] count]>0;
    BOOL showTabs=tabs.count>2;
    NSUInteger focus=[_model[@"focus"] unsignedIntegerValue];
    NSDictionary *profile=focus<rows.count ? rows[focus] : rows.firstObject;
    NSColor *ink=rgb(light?0x172433:0xf4f7fb), *muted=rgb(light?0x536273:0xb1bdca);
    NSColor *mint=rgb(light?0x08765b:0x78e4bd), *selected=rgb(light?0xd9f3e9:0x21443e);
    NSColor *hover=rgb(light?0xe4eaf0:0x353f4c), *card=rgb(light?0xeaf0f5:0x293340);
    NSColor *clear=NSColor.clearColor;
    _popup.appearance=[NSAppearance appearanceNamed:light?NSAppearanceNameAqua:NSAppearanceNameDarkAqua];
    CGFloat width=354;
    _fullHeight=showList ? count*46+(nodes.count?36+34*nodes.count:0) : 0;
    CGFloat top=68+(ready?66:0)+(showTabs?36:0);
    CGFloat limit=MAX(60, _anchor.y-NSMinY(_anchorScreen.visibleFrame)-top-62);
    CGFloat listHeight=MIN(MIN(366,limit),_fullHeight),height=top+listHeight+51;
    CGFloat anchor=0;
    SSHList *v=[[SSHList alloc] initWithFrame:NSMakeRect(0,0,width,height)];
    panelFill(v,rgb(light?0xf9fbfd:0x1b232e),18);
    v.layer.borderWidth=0.7;
    v.layer.borderColor=[ink colorWithAlphaComponent:.15].CGColor;
    NSView *badge=[[NSView alloc] initWithFrame:NSMakeRect(15,14,39,39)];
    panelFill(badge,ready?selected:card,12);
    NSImageView *logo=[NSImageView imageViewWithImage:_offIcon];
    logo.frame=NSMakeRect(5,5,29,29);
    logo.contentTintColor=ready?mint:muted;
    logo.imageScaling=NSImageScaleProportionallyUpOrDown;
    [badge addSubview:logo]; [v addSubview:badge];
    NSString *title=profile[@"name"]?:@"SSH Tunnel";
    NSTextField *nameLabel=caption(v,title,NSMakeRect(65,12,width-139,23),17,NSFontWeightSemibold,ink);
    nameLabel.toolTip=title;
    NSString *state=ready?(en?@"Connected":@"Подключено"):(en?@"Disconnected":@"Отключено");
    if(stopping)state=en?@"Disconnecting…":@"Отключение…";
    else if(running && !ready)state=en?@"Connecting…":@"Подключение…";
    else if(!rows.count)state=en?@"Add a profile to connect":@"Добавьте профиль";
    NSColor *signal=stopping || (running && !ready)?NSColor.systemOrangeColor:ready?mint:muted;
    NSView *dot=[[NSView alloc] initWithFrame:NSMakeRect(66,41,7,7)];
    panelFill(dot,signal,3.5); [v addSubview:dot];
    NSString *detail=[_model[@"node"] isKindOfClass:NSString.class]?_model[@"node"]:profile[@"mode"];
    NSString *subtitle=detail?[NSString stringWithFormat:@"%@ · %@",state,detail]:state;
    caption(v,subtitle,NSMakeRect(79,36,width-150,18),12,NSFontWeightMedium,signal).toolTip=subtitle;
    SSHPower *power=[[SSHPower alloc] initWithFrame:NSMakeRect(width-61,21,45,25)];
    power.title=@""; power.bordered=NO;
    [power setButtonType:NSButtonTypeSwitch];
    power.state=running?NSControlStateValueOn:NSControlStateValueOff;
    power.target=self; power.action=@selector(send:); power.tag=-1;
    power.enabled=!busy && (rows.count || running);
    power.hidden=!rows.count && !running;
    power.toolTip=running?(en?@"Disconnect":@"Отключить"):(en?@"Connect":@"Подключить");
    [power setAccessibilityLabel:power.toolTip];
    [v addSubview:power];
    _statsSecond=UINT64_MAX;
    if(ready) {
        SSHList *stats=[[SSHList alloc] initWithFrame:NSMakeRect(12,68,width-24,56)];
        panelFill(stats,card,11); [v addSubview:stats];
        NSArray *labels=en?@[@"Download",@"Upload",@"Duration"]:@[@"Загрузка",@"Отдача",@"Время"];
        NSArray *icons=@[@"arrow.down",@"arrow.up",@"clock"];
        for(int i=0;i<3;i++) {
            CGFloat x=12+i*110;
            if(i) {
                NSView *rule=[[NSView alloc] initWithFrame:NSMakeRect(x-12,11,1,34)];
                panelFill(rule,[muted colorWithAlphaComponent:.2],0); [stats addSubview:rule];
            }
            symbol(stats,icons[i],NSMakeRect(x,9,13,13),i==0?mint:i==1?rgb(light?0x2466ad:0x86bfff):muted);
            caption(stats,labels[i],NSMakeRect(x+17,8,79,16),11,NSFontWeightMedium,muted);
            NSTextField *value=caption(stats,@"—",NSMakeRect(x,27,98,20),13,NSFontWeightSemibold,ink);
            value.font=[NSFont monospacedDigitSystemFontOfSize:13 weight:NSFontWeightSemibold];
            if(i==0)_download=value; else if(i==1)_upload=value; else _duration=value;
        }
    }
    if(showTabs) {
        NSSegmentedControl *segments=[NSSegmentedControl segmentedControlWithLabels:tabs trackingMode:NSSegmentSwitchTrackingSelectOne target:self action:@selector(selectFilter:)];
        segments.frame=NSMakeRect(10,top-36,width-20,28);
        segments.segmentDistribution=NSSegmentDistributionFillProportionally;
        segments.selectedSegment=_filter?[tabs indexOfObject:_filter]:0;
        [v addSubview:segments];
    }
    NSScrollView *scroll=[[NSScrollView alloc] initWithFrame:NSMakeRect(8,top,width-16,listHeight)];
    scroll.drawsBackground=NO; scroll.hasVerticalScroller=YES; scroll.autohidesScrollers=YES;
    CGFloat rowWidth=width-16-(_fullHeight>listHeight?16:0);
    SSHList *doc=[[SSHList alloc] initWithFrame:NSMakeRect(0,0,rowWidth,_fullHeight)];
    _scroll=scroll;
    CGFloat y=0;
    for (NSDictionary *row in rows) {
        if(!showList) break;
        if (_filter && ![_filter isEqual:row[@"mode"]]) continue;
        BOOL active=[row[@"active"] boolValue];
        BOOL group=[row[@"nodes"] count]>0;
        BOOL expanded=group && [row[@"index"] isEqual:_expanded];
        SSHMenuButton *btn=[[SSHMenuButton alloc] init];
        btn.title=@""; btn.target=self; btn.action=@selector(send:);
        btn.bordered=NO; btn.alignment=NSTextAlignmentLeft; btn.tag=[row[@"index"] integerValue]+1;
        btn.frame=NSMakeRect(0,y,rowWidth,44); btn.enabled=group || !busy; if(group)btn.action=@selector(expand:);
        [btn style:active?selected:clear hover:active?selected:hover];
        NSString *name=row[@"name"];
        btn.toolTip=name;
        [btn setAccessibilityLabel:[NSString stringWithFormat:@"%@, %@",name,row[@"detail"]]];
        NSTextField *primary=[NSTextField labelWithString:name];
        primary.frame=NSMakeRect(8,4,282,18);
        primary.font=[NSFont systemFontOfSize:14 weight:NSFontWeightSemibold];
        primary.textColor=ink;
        primary.lineBreakMode=NSLineBreakByTruncatingTail;
        [btn addSubview:primary];
        NSTextField *detail=[NSTextField labelWithString:row[@"detail"]];
        detail.frame=NSMakeRect(8,23,282,16);
        detail.font=[NSFont systemFontOfSize:12];
        detail.textColor=active?mint:muted;
        detail.lineBreakMode=NSLineBreakByTruncatingTail;
        [btn addSubview:detail];
        NSImageView *hint=[NSImageView imageViewWithImage:[NSImage imageWithSystemSymbolName:expanded?@"chevron.down":active?@"checkmark":@"chevron.right" accessibilityDescription:active?(en?@"Connected":@"Подключено"):nil]];
        hint.frame=NSMakeRect(NSWidth(btn.frame)-32,13,18,18);
        hint.contentTintColor=active?mint:muted;
        [btn addSubview:hint];
        [doc addSubview:btn]; y+=46;
        if(!expanded) continue;
        anchor=y-46;
        NSSearchField *field=[[NSSearchField alloc] initWithFrame:NSMakeRect(16,y+4,rowWidth-22,28)];
        field.placeholderString=en?@"Search servers":@"Поиск по узлам";
        field.delegate=self; field.stringValue=query?:@"";
        [doc addSubview:field]; _search=field; y+=36;
        NSTextField *empty=[NSTextField labelWithString:en?@"No matches":@"Узлы не найдены"];
        empty.frame=NSMakeRect(26,y+6,280,20); empty.hidden=YES;
        [doc addSubview:empty]; _noResults=empty;
        for(NSDictionary *node in nodes) {
            BOOL connected=active && [node[@"selected"] boolValue];
            SSHNodeButton *b=[[SSHNodeButton alloc] initWithFrame:NSMakeRect(16,y,rowWidth-22,32)];
            b.target=self; b.action=@selector(send:); b.tag=btn.tag;
            b.node=[node[@"index"] integerValue]; b.enabled=!busy;
            b.title=@""; b.bordered=NO; b.toolTip=node[@"name"];
            [b style:connected?selected:clear hover:connected?selected:hover];
            NSTextField *label=[NSTextField labelWithString:node[@"name"]];
            label.lineBreakMode=NSLineBreakByTruncatingTail;
            label.frame=NSMakeRect(8,7,rowWidth-140,19); [b addSubview:label];
            NSTextField *ping=[NSTextField labelWithString:[node[@"ping"] stringByAppendingString:connected?@"  ✓":@""]];
            ping.frame=NSMakeRect(rowWidth-129,7,99,18);ping.font=[NSFont systemFontOfSize:12];
            ping.alignment=NSTextAlignmentRight;
            ping.textColor=connected && ![node[@"ping"] hasPrefix:@"TCP "]?mint:muted;
            [b addSubview:ping]; [b setAccessibilityLabel:node[@"name"]];
            [b setAccessibilityValue:ping.stringValue];
            [doc addSubview:b];y+=34;
        }
    }
    if(showList) { scroll.documentView=doc; [v addSubview:scroll]; }
    NSView *divider=[[NSView alloc] initWithFrame:NSMakeRect(15,height-48,width-30,1)];
    panelFill(divider,[muted colorWithAlphaComponent:.22],0); [v addSubview:divider];
    for(int i=0;i<2;++i) {
        NSString *label=i?(en?@"Quit":@"Выйти"):(en?@"Open SSH Tunnel":@"Открыть SSH Tunnel");
        SSHMenuButton *b=[[SSHMenuButton alloc] initWithFrame:NSMakeRect(i?width-99:8,height-41,i?91:width-111,33)];
        [b style:clear hover:hover];
        b.target=self; b.action=i?@selector(send:):@selector(open:);
        symbol(b,i?@"power":@"macwindow",NSMakeRect(9,8,17,17),muted);
        caption(b,label,NSMakeRect(32,7,NSWidth(b.frame)-34,19),13,NSFontWeightMedium,i?muted:ink);
        [b setAccessibilityLabel:label]; b.tag=i?-2:0;
        if(i)b.toolTip=en?@"Disconnect and quit SSH Tunnel":@"Отключиться и завершить SSH Tunnel";
        [v addSubview:b];
    }
    NSRect screen=_anchorScreen.frame;
    CGFloat x=MAX(NSMinX(screen)+8,MIN(_anchor.x-width/2,NSMaxX(screen)-width-8));
    [_popup setFrame:NSMakeRect(round(x),MAX(NSMinY(screen)+6,_anchor.y-height),width,height) display:NO];
    _popup.contentView=v;
    [_popup invalidateShadow];
    if(nodes.count) {
        if(query.length)[self controlTextDidChange:[NSNotification notificationWithName:NSControlTextDidChangeNotification object:_search]];
        [doc scrollPoint:NSMakePoint(0,query?offset:MAX(0,anchor-listHeight+150))];
        if(editing) { [v.window makeFirstResponder:_search]; _search.currentEditor.selectedRange=NSMakeRange(query.length,0); }
    }
}
@end

static SSHQuickMenu *menu;
bool ssh_menu_needs_stats(uint64_t seconds) {
    return menu.popup.visible && menu.duration && menu.statsSecond!=seconds;
}
void ssh_menu_stats(uint64_t seconds, const char *down, const char *up) {
    menu.statsSecond=seconds;
    menu.download.stringValue=[NSString stringWithUTF8String:down];
    menu.upload.stringValue=[NSString stringWithUTF8String:up];
    menu.duration.stringValue=[NSString stringWithFormat:@"%02llu:%02llu:%02llu",seconds/3600,(seconds/60)%60,seconds%60];
}
int ssh_menu_sync(const unsigned char *data, size_t length, int *node) {
    if (![NSThread isMainThread]) return 0;
    if (!menu) menu=[SSHQuickMenu new];
    if (!menu.main && NSApp.keyWindow!=menu.popup) menu.main=NSApp.mainWindow ?: NSApp.keyWindow;
    *node=(int)menu.pendingNode; menu.pendingNode=-1;
    NSInteger action=menu.pending; menu.pending=0;
    if(length) {
        NSDictionary *model=[NSJSONSerialization JSONObjectWithData:[NSData dataWithBytes:data length:length] options:0 error:nil];
        if(action>0) {
            NSUInteger i=action-1;
            NSArray *newRows=model[@"rows"], *oldRows=menu.model[@"rows"];
            if(i>=newRows.count || i>=oldRows.count || ![newRows[i][@"name"] isEqual:oldRows[i][@"name"]] ||
                ![newRows[i][@"mode"] isEqual:oldRows[i][@"mode"]]) action=0;
            else if(*node>=0) {
                NSString *before=nil,*after=nil;
                for(NSDictionary *n in oldRows[i][@"nodes"]) if([n[@"index"] intValue]==*node)before=n[@"name"];
                for(NSDictionary *n in newRows[i][@"nodes"]) if([n[@"index"] intValue]==*node)after=n[@"name"];
                if(![before isEqual:after])action=0;
            }
        }
        menu.model=model;
        NSImage *icon=[model[@"ready"] boolValue]?menu.onIcon:menu.offIcon;
        if(menu.item.button.image!=icon)menu.item.button.image=icon;
        menu.item.button.toolTip=[@"SSH Tunnel · " stringByAppendingString:model[@"status"]];
        if(menu.popup.visible) [menu rebuild];
    }
    return (int)action;
}
void ssh_menu_hide(void) { [menu hideToTray]; }
void ssh_menu_reveal_error(void) {
    if (!menu.trayOnly && (NSApp.hidden || menu.main.miniaturized)) [menu open:nil];
}
void ssh_menu_open(void) { [menu open:nil]; }
