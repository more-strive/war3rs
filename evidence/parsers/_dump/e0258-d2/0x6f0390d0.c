
void FUN_6f0390d0(int param_1)

{
  undefined4 uVar1;
  int iVar2;
  int iVar3;
  int *in_ECX;
  int iVar4;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  iVar2 = param_1;
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8b0038;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  (**(code **)(*in_ECX + 0x48))(param_1,DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  FUN_6f055ce0(in_ECX + 5);
  uVar1 = *(undefined4 *)(iVar2 + 0x10);
  local_8 = 0;
  FUN_6f04e1d0(0);
  iVar4 = 0;
  iVar3 = FUN_6f056960(&param_1);
  while (iVar3 != 0) {
    FUN_6f04e1d0(param_1);
    FUN_6f0391f0();
    iVar4 = iVar4 + 1;
    iVar3 = FUN_6f056960(&param_1);
  }
  FUN_6f04edf0(uVar1,iVar4);
  (**(code **)(*in_ECX + 0x50))(iVar2,0x40190064,0x400);
  (**(code **)(*in_ECX + 0x50))(iVar2,0x40190065,0x400);
  (**(code **)(*in_ECX + 0x50))(iVar2,0x40190066,0x400);
  (**(code **)(*in_ECX + 0x50))(iVar2,0x40190067,0x400);
  (**(code **)(*in_ECX + 0x50))(iVar2,0x40190068,0x400);
  local_8 = 0xffffffff;
  FUN_6f055e50();
  ExceptionList = local_10;
  return;
}

