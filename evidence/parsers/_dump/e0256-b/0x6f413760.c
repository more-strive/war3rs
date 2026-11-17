
void FUN_6f413760(int param_1,undefined4 param_2)

{
  undefined4 uVar1;
  int iVar2;
  int iVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  int iVar7;
  int iVar8;
  int *in_ECX;
  uint uVar9;
  
  FUN_6f413110(param_1,param_2);
  iVar3 = DAT_6fbe4238;
  if (param_1 == 0) {
    if (in_ECX[0xc] == 0) {
      FUN_6f038ae0();
    }
    iVar2 = FUN_6f668890();
    iVar3 = FUN_6f1cce70(*(undefined1 *)(iVar2 + 0x30),*(undefined2 *)(iVar3 + 0x28));
    if (iVar3 != 0) {
      iVar3 = in_ECX[0xc];
      if (iVar3 == 0) {
        iVar3 = FUN_6f038ae0();
      }
      uVar1 = *(undefined4 *)(iVar3 + 0x30);
      uVar4 = FUN_6f325fc0();
      uVar5 = FUN_6f3267d0();
      iVar3 = *in_ECX;
      uVar6 = (**(code **)(iVar3 + 0x32c))(1);
      (**(code **)(iVar3 + 0x340))(uVar4,uVar6);
      iVar3 = *in_ECX;
      uVar4 = (**(code **)(iVar3 + 0x330))(1);
      (**(code **)(iVar3 + 0x344))(uVar5,uVar4);
      iVar3 = thunk_FUN_6f31f800();
      if (iVar3 != 0) {
        iVar3 = (**(code **)(*in_ECX + 0x290))();
        uVar9 = 0;
        if (*(int *)(iVar2 + 0x2b0) != 0) {
          do {
            iVar7 = FUN_6f247c30(uVar9);
            if (iVar7 != 0) {
              uVar4 = *(undefined4 *)(iVar7 + 0x30);
              iVar8 = FUN_6f46f440(0x416d6f72,1,0,1,1);
              if (iVar8 != 0) {
                uVar4 = *(undefined4 *)(iVar8 + 0x18c);
              }
              iVar8 = FUN_6f3dd040(uVar4,uVar1);
              if (iVar8 != 0) {
                uVar4 = FUN_6f323260();
                FUN_6f3588a0(uVar4);
                iVar8 = FUN_6f23e5e0(uVar9);
                if ((iVar3 == 0) || (param_2 = 1, iVar8 == 0)) {
                  param_2 = 0;
                }
                uVar4 = (**(code **)(*in_ECX + 0x334))();
                (**(code **)(*in_ECX + 0x294))
                          (uVar9 + 0xd003b,uVar4,0xd0142,0,param_2,0,0,iVar7,0,0xffffffff);
              }
            }
            uVar9 = uVar9 + 1;
          } while (uVar9 < *(uint *)(iVar2 + 0x2b0));
        }
      }
    }
  }
  return;
}

