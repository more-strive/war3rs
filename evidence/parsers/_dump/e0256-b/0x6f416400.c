
void FUN_6f416400(uint param_1)

{
  int iVar1;
  int iVar2;
  undefined4 uVar3;
  int in_ECX;
  undefined4 local_13c;
  undefined4 local_138;
  undefined4 local_134;
  undefined4 local_130;
  undefined4 local_12c;
  undefined1 local_128 [256];
  undefined1 local_28 [32];
  uint local_8;
  
  local_8 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  local_12c = *(undefined4 *)(in_ECX + 0x34);
  if (param_1 < 0xd001f) {
    if ((0xd0019 < param_1) || ((0xd0006 < param_1 && (param_1 < 0xd000b)))) {
LAB_6f416443:
      FUN_6f412600(param_1);
      FUN_6f771125();
      return;
    }
  }
  else if (param_1 == 0xd01f3) goto LAB_6f416443;
  iVar1 = *(int *)(in_ECX + 0x30);
  if (iVar1 == 0) {
    iVar1 = FUN_6f038ae0();
  }
  uVar3 = *(undefined4 *)(iVar1 + 0x30);
  iVar1 = FUN_6f6ace60();
  if (iVar1 == 0) {
    iVar1 = FUN_6f63bb40();
    if (iVar1 == 0) {
      iVar1 = FUN_6f66ec30();
      if (iVar1 == 0) {
        iVar1 = FUN_6f3ffff0(param_1);
        if (iVar1 != 0) {
          iVar1 = thunk_FUN_6f31f800();
          if (iVar1 != 0) {
            iVar1 = FUN_6f3dd040(param_1,uVar3);
            if (iVar1 != 0) {
              if (*(int *)(in_ECX + 0x30) == 0) {
                FUN_6f038ae0();
              }
              local_138 = FUN_6f668890();
              iVar1 = FUN_6f247c30(param_1 - 0xd003b);
              if (iVar1 != 0) {
                local_130 = *(undefined4 *)(iVar1 + 0x30);
                iVar2 = FUN_6f46f440(0x416d6f72,1,0,1,1);
                if (iVar2 != 0) {
                  local_130 = *(undefined4 *)(iVar2 + 0x18c);
                }
                FUN_6f3fab20(0x100);
                FUN_6f3f8600(0x20);
                uVar3 = FUN_6f326b60();
                FUN_6f358750(uVar3);
                FUN_6f3dc270(iVar1,&local_13c,&local_134);
                iVar1 = FUN_6f23e5e0(param_1 - 0xd003b);
                if (iVar1 == 0) {
                  FUN_6f668dd0(local_128,0x100);
                  uVar3 = 0;
                  local_134 = 0;
                  local_13c = 0;
                }
                else {
                  uVar3 = FUN_6f662960();
                }
                FUN_6f3587f0(local_128,local_28,local_13c,local_134,uVar3);
              }
              FUN_6f771125();
              return;
            }
          }
        }
        goto LAB_6f41663f;
      }
    }
  }
  iVar1 = FUN_6f6ace60();
  if (iVar1 != 0) {
    FUN_6f4152a0(param_1);
    FUN_6f771125();
    return;
  }
  iVar1 = FUN_6f66ec30();
  if (iVar1 != 0) {
    FUN_6f4177c0(param_1);
    FUN_6f771125();
    return;
  }
LAB_6f41663f:
  FUN_6f415850(param_1);
  FUN_6f771125();
  return;
}

