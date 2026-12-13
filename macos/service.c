// The installer pins the signed UI of this build. Never trust a client-supplied path.
#include <Security/Security.h>
#include <CoreFoundation/CoreFoundation.h>
#include <bsm/audit.h>
#include <launch.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <spawn.h>
#include <poll.h>
#include <errno.h>
#include <unistd.h>
#include <fcntl.h>
#include <string.h>
#include <libproc.h>
#define CLIENT "/Applications/SSH Tunnel.app/Contents/MacOS/ssh-tunnel"
#define HELPER "/Library/PrivilegedHelperTools/com.sshvpn-connect.network/ssh-tunnel-net"

static bool authorized(int fd, const char *path, SecRequirementRef requirement) {
    struct stat console;
    uid_t uid;
    gid_t gid;
    if (getpeereid(fd,&uid,&gid) || stat("/dev/console",&console) ||
        uid != console.st_uid || uid == 0) return false;
    audit_token_t token;
    socklen_t len=sizeof(token);
    if(getsockopt(fd,SOL_LOCAL,LOCAL_PEERTOKEN,&token,&len) || len!=sizeof(token)) return false;
    CFDataRef audit=CFDataCreate(NULL,(const UInt8 *)&token,len);
    const void *keys[]={kSecGuestAttributeAudit}, *values[]={audit};
    CFDictionaryRef attrs=CFDictionaryCreate(NULL,keys,values,1,NULL,NULL);
    SecCodeRef code=NULL;
    OSStatus status=SecCodeCopyGuestWithAttributes(NULL,attrs,kSecCSDefaultFlags,&code);
    CFRelease(attrs); CFRelease(audit);
    if(status!=errSecSuccess) return false;
    pid_t pid;
    char actual[PROC_PIDPATHINFO_MAXSIZE];
    bool ok=SecCodeCheckValidity(code,kSecCSDefaultFlags,requirement)==errSecSuccess &&
        !getsockopt(fd,SOL_LOCAL,LOCAL_PEERPID,&pid,&(socklen_t){sizeof(pid)}) &&
        proc_pidpath(pid,actual,sizeof(actual))>0 && !strcmp(actual,path);
    CFRelease(code);
    return ok;
}

#ifndef SERVICE_TEST
int main(void) {
    int *fds=NULL;
    size_t count=0;
    SecRequirementRef requirement=NULL;
    if(geteuid()!=0 || SecRequirementCreateWithString(CFSTR("cdhash H\"" CLIENT_HASH "\""),
        kSecCSDefaultFlags,&requirement)!=errSecSuccess ||
        launch_activate_socket("Control",&fds,&count) || count!=1) return 1;
    int listener=fds[0];
    fcntl(listener,F_SETFD,FD_CLOEXEC);
    // One tunnel owns system routing at a time. launchd keeps the socket on idle exit.
    for(;;) {
        struct pollfd p={.fd=listener,.events=POLLIN};
        int n=poll(&p,1,60000);
        if(n<0 && errno==EINTR) continue;
        if(n<=0) return n<0;
        int fd=accept(listener,NULL,NULL);
        if(fd<0) continue;
        if(!authorized(fd,CLIENT,requirement)) {close(fd);continue;}
        posix_spawn_file_actions_t actions;
        if(posix_spawn_file_actions_init(&actions)) {close(fd);continue;}
        pid_t child;
        char *argv[]={HELPER,"--session",NULL};
        char *env[]={"PATH=/usr/bin:/bin:/usr/sbin:/sbin","HOME=/var/root",NULL};
        int rc=posix_spawn_file_actions_adddup2(&actions,fd,STDIN_FILENO);
        if(!rc) rc=posix_spawn_file_actions_addclose(&actions,fd);
        if(!rc) rc=posix_spawn(&child,HELPER,&actions,NULL,argv,env);
        posix_spawn_file_actions_destroy(&actions);
        close(fd);
        if(!rc) while(waitpid(child,NULL,0)<0 && errno==EINTR) {}
    }
}
#endif
