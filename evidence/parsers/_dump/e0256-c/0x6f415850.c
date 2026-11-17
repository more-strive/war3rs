
void FUN_6f415850(uint param_1)

{
  undefined4 uVar1;
  undefined4 uVar2;
  undefined4 uVar3;
  int iVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  int *in_ECX;
  undefined1 local_88 [128];
  uint local_8;
  
  local_8 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  if (param_1 < 0xd001f) {
    if ((param_1 < 0xd001a) && ((param_1 < 0xd0007 || (0xd000a < param_1)))) {
LAB_6f4158b0:
      uVar1 = FUN_6f326fe0();
      uVar2 = FUN_6f3270a0(1);
      uVar3 = FUN_6f326b60();
      iVar4 = (**(code **)(*in_ECX + 0x304))(param_1);
      FUN_6f358750(uVar3);
      if (iVar4 != 0) {
        uVar3 = (**(code **)(*in_ECX + 0x30c))(param_1);
        uVar5 = FUN_6f671320(uVar3);
        uVar6 = FUN_6f669fc0(uVar5);
        FUN_6f3587b0(uVar1,0,uVar2,uVar6,uVar5,uVar3);
        FUN_6f771125();
        return;
      }
      FUN_6f326dd0(param_1,0);
      FUN_6f3587b0(uVar1,local_88,uVar2,0,0,0);
      FUN_6f771125();
      return;
    }
  }
  else if (param_1 != 0xd01f3) goto LAB_6f4158b0;
  FUN_6f412600(param_1);
  FUN_6f771125();
  return;
}

