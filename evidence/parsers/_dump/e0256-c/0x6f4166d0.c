
void FUN_6f4166d0(uint param_1)

{
  int iVar1;
  int *piVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  int *in_ECX;
  undefined1 *puVar7;
  undefined4 uVar8;
  undefined1 local_88 [128];
  uint local_8;
  
  local_8 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  if (param_1 < 0xd001f) {
    if ((param_1 < 0xd001a) && ((param_1 < 0xd0007 || (0xd000a < param_1)))) {
LAB_6f416733:
      iVar1 = FUN_6f6ace60();
      if (iVar1 == 0) {
        FUN_6f415850(param_1);
        FUN_6f771125();
        return;
      }
      piVar2 = (int *)in_ECX[0xc];
      if (piVar2 == (int *)0x0) {
        piVar2 = (int *)FUN_6f038ae0();
      }
      (**(code **)(*piVar2 + 0xec))();
      iVar1 = (**(code **)(*in_ECX + 0x304))(param_1);
      uVar3 = FUN_6f6ac3c0();
      uVar4 = FUN_6f326fe0();
      uVar5 = FUN_6f3270a0(1);
      uVar6 = FUN_6f326b60();
      FUN_6f358750(uVar6);
      if (iVar1 == 0) {
        FUN_6f326dd0(param_1,uVar3);
        uVar8 = 0;
        uVar3 = 0;
        uVar6 = 0;
        puVar7 = local_88;
      }
      else {
        uVar8 = 0;
        uVar3 = FUN_6f6ad240(0);
        uVar6 = FUN_6f6ac570(uVar3);
        puVar7 = (undefined1 *)0x0;
      }
      FUN_6f3587b0(uVar4,puVar7,uVar5,uVar6,uVar3,uVar8);
      FUN_6f771125();
      return;
    }
  }
  else if (param_1 != 0xd01f3) goto LAB_6f416733;
  FUN_6f412600(param_1);
  FUN_6f771125();
  return;
}

