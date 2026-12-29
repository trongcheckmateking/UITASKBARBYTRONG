"""Host tests for main.cpp close/reopen/quit decisions using a fake Windows shell.
Run python test_resident.py with g++ in PATH. No Windows APIs or registry calls.
"""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess
cpp=Path(__file__).with_name("main.cpp").read_text(encoding="utf8")
def part(a,b):
    i=cpp.index(a)
    return cpp[i:cpp.index(b,i)]
code=r"""
#include <cassert>
#include <cstdio>
enum {TRAY_EVENT=1,WM_LBUTTONUP,WM_RBUTTONUP,WM_CLOSE,WM_QUERYENDSESSION,WM_ENDSESSION,QUIT_ALL_MSG,WM_DESTROY};
enum {SW_HIDE,SW_RESTORE,SW_MINIMIZE,TRUE=1,WAIT_OBJECT_0=0};
struct {int mode;bool busy;} v;
int mainWnd=1,widget=2,launched,shown,stopped,alerts,destroyed,raised,menu,quit,synced,clockms,startWait,targetMode;
bool closing,engine,tray,registered,ended;
int get(const wchar_t*, int x){return x;}
int GetTickCount64(){return clockms;}
int WaitForSingleObject(int,int){return ended?0:1;}
bool IsWindowVisible(int){return shown!=SW_HIDE;}
bool owned(){return engine;}
void syncChoices(){synced++;}
void ShowWindow(int h,int state){assert(h==mainWnd);shown=state;}
bool trayIcon(int h,bool remove=false){assert(h==mainWnd);registered=tray&&!remove;return registered;}
void raisePanel(){raised++;shown=SW_RESTORE;}
void trayMenu(int){menu++;}
void dock(int m){assert(!m);stopped++;targetMode=0;v.busy=true;}
void mode(int n){v.mode=n;v.busy=false;targetMode=0;}
void alert(const wchar_t*){alerts++;}
void DestroyWindow(int h){if(h==mainWnd)destroyed++;}
void PostQuitMessage(int){quit++;}
int DefWindowProcW(int,int,int,int){return 0;}
"""
code+=part("static void pollDock()","static void wallpaper()")
code+="int receive(int msg,int wp=1,int lp=0){int h=mainWnd;switch(msg){\n"
code+=part("    case TRAY_EVENT:","static int recovery()")
code+=r"""
int main(){
    for(int m:{0,1,2})for(int busy:{0,1})for(int available:{0,1}){
        tray=available;v={m,bool(busy)};closing=false;engine=m!=0;
        receive(WM_CLOSE);
        assert(shown==(available?SW_HIDE:SW_MINIMIZE));
        assert(!destroyed&&!stopped&&!closing&&v.mode==m&&v.busy==busy);
        receive(TRAY_EVENT,1,WM_LBUTTONUP);assert(shown==SW_RESTORE);
        receive(TRAY_EVENT,1,WM_RBUTTONUP);
    }
    assert(raised==12&&menu==12);
    v={2,false};engine=true;assert(receive(WM_QUERYENDSESSION)==TRUE&&synced==1);
    receive(WM_ENDSESSION);assert(!registered);
    receive(QUIT_ALL_MSG);assert(stopped==1&&closing&&!destroyed);
    engine=false;ended=true;pollDock();assert(destroyed==1);
    receive(WM_DESTROY);assert(quit==1&&!registered);
    closing=false;receive(QUIT_ALL_MSG);assert(destroyed==2);
    v={0,true};targetMode=1;ended=false;
    receive(QUIT_ALL_MSG);assert(closing&&stopped==1);
    engine=true;pollDock();assert(stopped==2&&v.busy&&!targetMode);
    engine=false;ended=true;pollDock();assert(destroyed==3);
    closing=false;targetMode=1;clockms=16000;shown=SW_HIDE;
    pollDock();assert(alerts==1&&shown==SW_RESTORE&&!closing);
    puts("PASS simulated resident decisions: 12 hide cases, tray callbacks, session end, quit, busy quit and timeout recovery");
}
"""
with TemporaryDirectory() as d:
    path=Path(d)/"test.cpp"
    path.write_text("#include <initializer_list>\n"+code,encoding="utf-8")
    exe=path.with_suffix('.exe')
    subprocess.run(["g++","-std=c++17","-o",str(exe),str(path)],check=True)
    subprocess.run([str(exe)],check=True)
