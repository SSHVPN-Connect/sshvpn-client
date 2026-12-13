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
@interface SSHMenuBackground : SSHList
@end
@implementation SSHMenuBackground
- (void)drawRect:(NSRect)dirty {
    NSBezierPath *path=[NSBezierPath bezierPathWithRoundedRect:NSInsetRect(self.bounds,.5,.5) xRadius:19 yRadius:19];
    [[[NSGradient alloc] initWithStartingColor:rgb(0x36383f) endingColor:rgb(0x243542)] drawInBezierPath:path angle:75];
    [[NSColor colorWithWhite:1 alpha:.22] setStroke];
    [path stroke];
}
@end

@interface SSHMenuButton : NSButton
@end
@implementation SSHMenuButton
- (BOOL)acceptsFirstMouse:(NSEvent *)event { return YES; }
- (NSView *)hitTest:(NSPoint)point {return [super hitTest:point] ? self : nil;}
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
        _popup.appearance=[NSAppearance appearanceNamed:NSAppearanceNameDarkAqua];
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
    _search=nil; _scroll=nil;
}
- (void)expand:(NSButton *)sender {
    NSNumber *key=@(sender.tag-1);
    _expanded=[key isEqual:_expanded]?nil:key;
    _choseExpansion=YES; _search=nil;
    [self rebuild];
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
    CGFloat width=354;
    _fullHeight=MAX(1,count)*46+(nodes.count?36+34*nodes.count:0);
    CGFloat listHeight=MIN(366,_fullHeight),height=184+listHeight;
    CGFloat anchor=0;
    SSHList *v=[[SSHMenuBackground alloc] initWithFrame:NSMakeRect(0,0,width,height)];
    NSImageView *logo=[NSImageView imageViewWithImage:ready?_onIcon:_offIcon];
    logo.frame=NSMakeRect(15,17,26,26);
    logo.imageScaling=NSImageScaleProportionallyUpOrDown;
    [v addSubview:logo];
    NSTextField *title=[NSTextField labelWithString:@"SSH Tunnel"];
    title.textColor=rgb(0xf5f6fa); title.font=[NSFont boldSystemFontOfSize:16]; title.frame=NSMakeRect(50,9,230,21);
    [v addSubview:title];
    NSTextField *status=[NSTextField labelWithString:_model[@"status"]];
    status.font=[NSFont systemFontOfSize:12]; status.textColor=rgb(0xbcc3cc);
    status.lineBreakMode=NSLineBreakByTruncatingTail; status.frame=NSMakeRect(50,31,226,18);
    status.toolTip=status.stringValue;
    [v addSubview:status];
    SSHPower *power=[[SSHPower alloc] initWithFrame:NSMakeRect(width-61,17,45,25)];
    power.title=@""; power.bordered=NO;
    [power setButtonType:NSButtonTypeSwitch];
    power.state=[_model[@"running"] boolValue]?NSControlStateValueOn:NSControlStateValueOff;
    power.target=self; power.action=@selector(send:); power.tag=-1;
    power.enabled=!busy && (rows.count || power.state);
    [power setAccessibilityLabel:en?@"Connection":@"Подключение"];
    [v addSubview:power];
    NSSegmentedControl *segments=[NSSegmentedControl segmentedControlWithLabels:tabs trackingMode:NSSegmentSwitchTrackingSelectOne target:self action:@selector(selectFilter:)];
    segments.frame=NSMakeRect(10,58,width-20,28);
    segments.segmentDistribution=NSSegmentDistributionFillEqually;
    segments.selectedSegment=_filter?[tabs indexOfObject:_filter]:0;
    [v addSubview:segments];
    NSScrollView *scroll=[[NSScrollView alloc] initWithFrame:NSMakeRect(8,93,width-16,listHeight)];
    scroll.drawsBackground=NO; scroll.hasVerticalScroller=YES; scroll.autohidesScrollers=YES;
    SSHList *doc=[[SSHList alloc] initWithFrame:NSMakeRect(0,0,width-16,_fullHeight)];
    _scroll=scroll;
    CGFloat y=0;
    for (NSDictionary *row in rows) {
        if (_filter && ![_filter isEqual:row[@"mode"]]) continue;
        BOOL active=[row[@"active"] boolValue];
        BOOL group=[row[@"nodes"] count]>0;
        BOOL expanded=group && [row[@"index"] isEqual:_expanded];
        SSHMenuButton *btn=[[SSHMenuButton alloc] init];
        btn.title=@""; btn.target=self; btn.action=@selector(send:);
        btn.bordered=NO; btn.alignment=NSTextAlignmentLeft; btn.tag=[row[@"index"] integerValue]+1;
        btn.frame=NSMakeRect(0,y,width-16,44); btn.enabled=group || !busy; if(group)btn.action=@selector(expand:);
        btn.wantsLayer=YES; btn.layer.cornerRadius=9;
        if(active && !expanded) btn.layer.backgroundColor=rgb(0x30534e).CGColor;
        NSString *name=row[@"name"];
        btn.toolTip=name;
        [btn setAccessibilityLabel:[NSString stringWithFormat:@"%@, %@",name,row[@"detail"]]];
        NSTextField *primary=[NSTextField labelWithString:name];
        primary.frame=NSMakeRect(8,4,282,18);
        primary.font=[NSFont systemFontOfSize:14 weight:NSFontWeightSemibold];
        primary.textColor=rgb(0xf5f6fa);
        primary.lineBreakMode=NSLineBreakByTruncatingTail;
        [btn addSubview:primary];
        NSTextField *detail=[NSTextField labelWithString:row[@"detail"]];
        detail.frame=NSMakeRect(8,23,282,16);
        detail.font=[NSFont systemFontOfSize:12];
        detail.textColor=active && !expanded?rgb(0xa7e8c9):rgb(0xbcc3cc);
        detail.lineBreakMode=NSLineBreakByTruncatingTail;
        [btn addSubview:detail];
        NSImageView *hint=[NSImageView imageViewWithImage:[NSImage imageWithSystemSymbolName:expanded?@"chevron.down":active?@"checkmark":@"chevron.right" accessibilityDescription:active?(en?@"Connected":@"Подключено"):nil]];
        hint.frame=NSMakeRect(NSWidth(btn.frame)-32,13,18,18);
        hint.contentTintColor=active?rgb(0xc4ffde):rgb(0xbcc3cc);
        [btn addSubview:hint];
        [doc addSubview:btn]; y+=46;
        if(!expanded) continue;
        anchor=y-46;
        NSSearchField *field=[[NSSearchField alloc] initWithFrame:NSMakeRect(18,y+4,302,28)];
        field.placeholderString=en?@"Search servers":@"Поиск по узлам";
        field.delegate=self; field.stringValue=query?:@"";
        [doc addSubview:field]; _search=field; y+=36;
        NSTextField *empty=[NSTextField labelWithString:en?@"No matches":@"Узлы не найдены"];
        empty.frame=NSMakeRect(26,y+6,280,20); empty.hidden=YES;
        [doc addSubview:empty]; _noResults=empty;
        for(NSDictionary *node in nodes) {
            BOOL connected=active && [node[@"selected"] boolValue];
            SSHNodeButton *b=[[SSHNodeButton alloc] initWithFrame:NSMakeRect(16,y,306,32)];
            b.target=self; b.action=@selector(send:); b.tag=btn.tag;
            b.node=[node[@"index"] integerValue]; b.enabled=!busy;
            b.title=@""; b.bordered=NO; b.toolTip=node[@"name"];
            b.wantsLayer=YES; b.layer.cornerRadius=8;
            if(connected)b.layer.backgroundColor=rgb(0x30534e).CGColor;
            NSTextField *label=[NSTextField labelWithString:node[@"name"]];
            label.lineBreakMode=NSLineBreakByTruncatingTail;
            label.frame=NSMakeRect(8,7,190,19); [b addSubview:label];
            NSTextField *ping=[NSTextField labelWithString:[node[@"ping"] stringByAppendingString:connected?@"  ✓":@""]];
            ping.frame=NSMakeRect(199,7,99,18);ping.font=[NSFont systemFontOfSize:12];
            ping.alignment=NSTextAlignmentRight;
            ping.textColor=connected && ![node[@"ping"] hasPrefix:@"TCP "]?rgb(0xa7e8c9):rgb(0xbcc3cc);
            [b addSubview:ping]; [b setAccessibilityLabel:node[@"name"]];
            [b setAccessibilityValue:ping.stringValue];
            [doc addSubview:b];y+=34;
        }
    }
    if(!count) {
        NSTextField *empty=[NSTextField labelWithString:en?@"Add a profile in SSH Tunnel":@"Добавьте профиль в SSH Tunnel"];
        empty.frame=NSMakeRect(12,12,310,20);[doc addSubview:empty];
    }
    scroll.documentView=doc; [v addSubview:scroll];
    NSBox *line=[NSBox new]; line.boxType=NSBoxSeparator; line.frame=NSMakeRect(12,height-82,width-24,1);[v addSubview:line];
    for(int i=0;i<2;++i){
        NSString *label=i?(en?@"Quit SSH Tunnel":@"Завершить SSH Tunnel"):(en?@"Open SSH Tunnel":@"Открыть SSH Tunnel");
        NSButton *b=[NSButton buttonWithTitle:label target:self action:i?@selector(send:):@selector(open:)];
        b.bordered=NO; b.alignment=NSTextAlignmentLeft; b.frame=NSMakeRect(16,height-76+33*i,width-32,32);
        b.attributedTitle=[[NSAttributedString alloc] initWithString:label attributes:@{NSFontAttributeName:[NSFont systemFontOfSize:13],NSForegroundColorAttributeName:rgb(0xc3cad2)}];
        b.tag=-2; [v addSubview:b];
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
