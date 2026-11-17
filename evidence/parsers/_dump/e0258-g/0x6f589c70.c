
void FUN_6f589c70(void)

{
  int *piVar1;
  int iVar2;
  int *in_ECX;
  float10 fVar3;
  undefined1 *puVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined1 local_18 [4];
  int local_14;
  int local_10;
  int local_c;
  int local_8;
  
  in_ECX[8] = in_ECX[8] | 0x200;
  piVar1 = (int *)in_ECX[0xc];
  if (piVar1 == (int *)0x0) {
    piVar1 = (int *)FUN_6f038ae0();
  }
  piVar1[0x17] = piVar1[0x17] & 0xfbffffff;
  uVar8 = 0;
  uVar6 = 0;
  uVar5 = 0;
  FUN_6f6a0ad0(0,0,0);
  FUN_6f18ed70(uVar5,uVar6,uVar8);
  FUN_6f40a6d0();
  local_8 = in_ECX[0x26];
  local_c = in_ECX[0x2a];
  (**(code **)(*in_ECX + 0x348))(local_18);
  FUN_6f668890();
  local_10 = FUN_6f669fc0();
  local_14 = FUN_6f671320();
  iVar2 = FUN_6f02a380(0);
  if (iVar2 == 0) {
    iVar2 = FUN_6f669fc0();
    local_10 = local_10 - iVar2;
    iVar2 = FUN_6f671320();
    local_14 = local_14 - iVar2;
  }
  puVar4 = local_18;
  uVar7 = 0;
  uVar8 = 0;
  uVar6 = 0;
  FUN_6f053b90(puVar4,0,0,0);
  FUN_6f0527e0(puVar4);
  uVar5 = FUN_6f052f30();
  FUN_6f23db10(uVar5,uVar6,uVar8,uVar7);
  puVar4 = local_18;
  uVar7 = 0;
  uVar8 = 0;
  uVar6 = 0;
  FUN_6f053b90(puVar4,0,0,0);
  FUN_6f0527e0(puVar4);
  uVar5 = FUN_6f052f30();
  FUN_6f23db50(uVar5,uVar6,uVar8,uVar7);
  if ((in_ECX[8] & 0x100U) == 0) {
    fVar3 = (float10)FUN_6f32ffc0();
    in_ECX[0x2b] = (int)(float)fVar3;
    fVar3 = (float10)FUN_6f32ffc0();
    in_ECX[0x2c] = (int)(float)fVar3;
    FUN_6f653220(local_8,0x102,0,0,0,0,ABS((float)in_ECX[0x2b] - (float)fVar3) < 0.05,0,in_ECX,1);
    piVar1[0x19] = piVar1[0x19] | 0xc00;
    uVar5 = FUN_6f64d430();
    FUN_6f64d430(uVar5);
    uVar5 = FUN_6f0528b0(uVar5);
    FUN_6f652c40(uVar5);
  }
  else {
    iVar2 = in_ECX[0x2a];
    FUN_6f652c80(0x102,iVar2,local_8);
    piVar1[0x19] = piVar1[0x19] | 0xc00;
    FUN_6f677000(iVar2);
    iVar2 = local_8;
    FUN_6f67a100(local_8);
    FUN_6f64be00(iVar2);
    FUN_6f471040(1);
  }
  (**(code **)(*piVar1 + 0x8c))(4,0,1);
  FUN_6f660110(piVar1[0xc]);
  FUN_6f676610(1);
  return;
}

