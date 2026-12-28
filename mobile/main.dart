import 'dart:math';
import 'package:path_provider/path_provider.dart';
import 'dart:async';
import 'dart:ffi';
import 'dart:io';
import 'dart:typed_data';
import 'dart:ui' as ui;
import 'package:flutter/material.dart';
final lib = Platform.isAndroid ? DynamicLibrary.open('libhearthdesk.so') : DynamicLibrary.process();
final connect=lib.lookupFunction<Int32 Function(Uint32),int Function(int)>('hd_connect');
final close=lib.lookupFunction<Void Function(),void Function()>('hd_close');
final identity=lib.lookupFunction<Int32 Function(Int64,Int64,Int64,Int64),int Function(int,int,int,int)>('hd_identity');
Future<bool> setup()async{
 try{
 final dir=await getApplicationSupportDirectory();
 final f=File('${dir.path}/device.key');
 if(!await f.exists()){
 final rng=Random.secure();
 await f.writeAsBytes(List.generate(32,(_)=>rng.nextInt(256)),flush:true);
 }
 final data=ByteData.sublistView(await f.readAsBytes());
 int part(int i)=>data.getInt64(i,Endian.little);
 return data.lengthInBytes==32 && identity(part(0),part(8),part(16),part(24))==1;
 }catch(_){return false;}
}
final poll=lib.lookupFunction<Int32 Function(),int Function()>('hd_poll');
final width=lib.lookupFunction<Int32 Function(),int Function()>('hd_width');
final height=lib.lookupFunction<Int32 Function(),int Function()>('hd_height');
final text=lib.lookupFunction<Int32 Function(Uint32),int Function(int)>('hd_text');
final pixels=lib.lookupFunction<Pointer<Uint8> Function(),Pointer<Uint8> Function()>('hd_pixels');
String notice(){final b=<int>[];for(var i=0;i<512;i++){final v=text(i);if(v==0)break;b.add(v);}return String.fromCharCodes(b);}
const mint=Color(0xff5ee8be);
void main()async{
 WidgetsFlutterBinding.ensureInitialized();
 if(!await setup()){runApp(const MaterialApp(home:Scaffold(body:Center(child:Text('Unable to load this device identity. Check app storage.')))));return;}
 runApp(MaterialApp(debugShowCheckedModeBanner:false,title:'HearthDesk',theme:ThemeData(brightness:Brightness.dark,scaffoldBackgroundColor:const Color(0xff0e141c),colorScheme:ColorScheme.fromSeed(seedColor:mint,brightness:Brightness.dark)),home:const Viewer()));}
class Viewer extends StatefulWidget{
 const Viewer({super.key});
 @override State<Viewer> createState()=>_Viewer();
}
class _Viewer extends State<Viewer> with WidgetsBindingObserver{
 final ip=TextEditingController();
 Timer? timer;ui.Image? frame;
 int stage=0,epoch=0;
 bool pending=false;
 String message='';
 @override void initState(){super.initState();WidgetsBinding.instance.addObserver(this);}
 void reset([String reason='']){
 timer?.cancel();epoch++;close();frame?.dispose();frame=null;pending=false;stage=0;message=reason;if(mounted)setState((){});
 }
 @override void didChangeAppLifecycleState(AppLifecycleState state){if(state==AppLifecycleState.paused||state==AppLifecycleState.detached){reset();}}
 @override void dispose(){WidgetsBinding.instance.removeObserver(this);timer?.cancel();epoch++;close();frame?.dispose();ip.dispose();super.dispose();}
 void start(){
 FocusScope.of(context).unfocus();
 final a=InternetAddress.tryParse(ip.text.trim());
 if(a==null||a.type!=InternetAddressType.IPv4||connect(a.rawAddress.fold<int>(0,(x,y)=>(x<<8)|y))!=1){reset('Enter the private IPv4 address shown on a computer on your Wi-Fi.');return;}
 setState((){stage=1;message='';});
 timer=Timer.periodic(const Duration(milliseconds:16),(_)=>tick());
 }
 void tick(){
 if(pending)return;
 final s=poll();
 if(s<0){reset(notice());return;}
 if(s==5){
 final w=width(),h=height(),id=epoch;
 final data=Uint8List.fromList(pixels().asTypedList(w*h*4));
 pending=true;
 ui.decodeImageFromPixels(data,w,h,ui.PixelFormat.rgba8888,(image){
 if(!mounted||id!=epoch){image.dispose();return;}
 final old=frame;
 setState((){frame=image;pending=false;stage=4;});
 old?.dispose();
 });
 }else if(s!=stage){setState((){stage=s;});}
 }
 @override Widget build(BuildContext context){
 return Scaffold(body:SafeArea(child:Column(children:[
 Padding(padding:const EdgeInsets.symmetric(horizontal:16,vertical:6),child:Row(children:[
 const Icon(Icons.home_rounded,color:Color(0xffffb664)),const SizedBox(width:8),const Expanded(child:Text('HearthDesk',style:TextStyle(fontSize:21,fontWeight:FontWeight.bold))),
 if(stage!=0)TextButton(onPressed:()=>reset(),child:const Text('Disconnect',style:TextStyle(color:Color(0xffffa0a3))))
 ])),
 Expanded(child:frame!=null?InteractiveViewer(maxScale:6,child:Center(child:RawImage(image:frame,fit:BoxFit.contain,filterQuality:FilterQuality.medium))):
 Center(child:SingleChildScrollView(padding:const EdgeInsets.all(22),child:ConstrainedBox(constraints:const BoxConstraints(maxWidth:460),child:AnimatedSwitcher(duration:MediaQuery.disableAnimationsOf(context)?Duration.zero:const Duration(milliseconds:200),child:Column(key:ValueKey(stage),crossAxisAlignment:CrossAxisAlignment.stretch,children:[
 const Text('VIEW ONLY   /   PRIVATE LAN',style:TextStyle(color:mint,letterSpacing:1.4)),const SizedBox(height:18),
 if(stage==0)...[
 const Text('View a computer',style:TextStyle(fontSize:29,fontWeight:FontWeight.bold)),
 const SizedBox(height:12),const Text('Join the same Wi-Fi and open HearthDesk 0.4.0 on the computer. Enter the address under This computer.'),
 const SizedBox(height:18),TextField(controller:ip,keyboardType:TextInputType.text,autocorrect:false,decoration:const InputDecoration(border:OutlineInputBorder(),labelText:'Private IPv4 address'),onSubmitted:(_)=>start()),
 if(message.isNotEmpty)Padding(padding:const EdgeInsets.only(top:12),child:Text(message,style:const TextStyle(color:Colors.orangeAccent))),
 const SizedBox(height:16),FilledButton(onPressed:start,child:const Text('Connect'))
 ]else ...[const LinearProgressIndicator(),const SizedBox(height:16),Text(stage==1?'Connecting…':stage==3?'Checking device access…':'Receiving the first frame…')]
 ]))))))])));
 }
}
