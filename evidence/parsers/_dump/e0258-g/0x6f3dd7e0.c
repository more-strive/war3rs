
void FUN_6f3dd7e0(int param_1,int param_2,int param_3)

{
  int iVar1;
  int iVar2;
  undefined4 uVar3;
  int *piVar4;
  int iVar5;
  int *in_ECX;
  undefined4 *puVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined4 uVar9;
  int local_18;
  undefined4 *local_14;
  int local_10;
  int local_c;
  int local_8;
  
  if (in_ECX[0x28] <= param_1) {
    return;
  }
  local_8 = in_ECX[0xc];
  if (local_8 == 0) {
    local_8 = FUN_6f038ae0();
  }
  iVar1 = in_ECX[param_1 + 0x29];
  if ((in_ECX[param_1 * 3 + 0x32] & in_ECX[param_1 * 3 + 0x31]) == 0xffffffff) {
    uVar3 = 0;
  }
  else {
    uVar3 = FUN_6f044150();
  }
  piVar4 = (int *)FUN_6f1b9690(uVar3);
  iVar2 = *piVar4;
  if (local_14 != (undefined4 *)0x0) {
    piVar4 = local_14 + 1;
    *piVar4 = *piVar4 + -1;
    if (*piVar4 == 0) {
      (**(code **)*local_14)();
    }
  }
  local_c = in_ECX[param_1 + 0x47];
  if (param_3 == 0) {
    param_3 = FUN_6f668890();
  }
  iVar5 = FUN_6f6ace60();
  if (iVar5 != 0) {
    if (param_2 != 0) {
      FUN_6f65ee40(iVar1);
    }
    FUN_6f02a4b0("ResearchRefundRate",0);
    piVar4 = &local_10;
    uVar9 = 0;
    uVar8 = 0;
    uVar7 = 0;
    FUN_6f6ac570(piVar4,0,0,0);
    FUN_6f053b90();
    FUN_6f0527e0(piVar4);
    uVar3 = FUN_6f052f30();
    FUN_6f23db10(uVar3,uVar7,uVar8,uVar9);
    piVar4 = &local_10;
    uVar9 = 0;
    uVar8 = 0;
    uVar7 = 0;
    FUN_6f6ad240(piVar4,0,0,0);
    FUN_6f053b90();
    FUN_6f0527e0(piVar4);
    uVar3 = FUN_6f052f30();
    FUN_6f23db50(uVar3,uVar7,uVar8,uVar9);
  }
  iVar5 = FUN_6f66ec30();
  if (iVar5 != 0) {
    if (param_2 != 0) {
      if (iVar2 == 0) {
        FUN_6f65fdb0(iVar1);
      }
      else {
        FUN_6f65cd10();
      }
    }
    param_2 = DAT_6fbb81d4;
    local_10 = 0;
    local_8 = 0;
    if (iVar2 == 0) {
      FUN_6f02a4b0("TrainRefundRate",0);
      param_2 = local_10;
      local_8 = FUN_6f669fc0();
      local_10 = FUN_6f671320();
    }
    else {
      FUN_6f02a4b0("ReviveRefundRate",0);
      param_2 = local_18;
      FUN_6f3dc270(iVar2,&local_10,&local_8);
      local_10 = local_8;
    }
    if ((in_ECX[0x27] & 1 << ((byte)param_1 & 0x1f)) == 0) {
      uVar9 = 0;
      uVar8 = 0;
      uVar7 = 0;
      puVar6 = &param_2;
      FUN_6f053b90(puVar6,0,0,0);
      FUN_6f0527e0(puVar6);
      uVar3 = FUN_6f052f30();
      FUN_6f23db10(uVar3,uVar7,uVar8,uVar9);
      puVar6 = &param_2;
      uVar9 = 0;
      uVar8 = 0;
      uVar7 = 0;
      FUN_6f053b90(puVar6,0,0,0);
      FUN_6f0527e0(puVar6);
      uVar3 = FUN_6f052f30();
      FUN_6f23db50(uVar3,uVar7,uVar8,uVar9);
    }
    else {
      iVar5 = FUN_6f039860();
      FUN_6f039900(iVar5 + 1);
    }
    if (iVar2 != 0) {
      FUN_6f23d960(iVar2,local_c,1);
    }
  }
  if (param_1 == 0) {
    iVar5 = FUN_6f66ec30();
    if ((iVar5 != 0) || (iVar2 != 0)) {
      if (in_ECX[0x25] == 0) {
        if (in_ECX[0x26] == 0) {
          (**(code **)(*in_ECX + 0x314))(param_3,iVar1,0);
          FUN_6f400650();
          goto LAB_6f3ddadc;
        }
      }
      else {
        FUN_6f235360();
      }
      if (in_ECX[0x26] != 0) {
        FUN_6f235360();
      }
    }
    FUN_6f400650();
  }
  else {
    if (in_ECX[0xc] == 0) {
      FUN_6f038ae0();
    }
    FUN_6f359b00();
  }
LAB_6f3ddadc:
  FUN_6f23e630(iVar1,iVar2 != 0);
  FUN_6f3e9500(param_1);
  FUN_6f3e4860();
  return;
}

